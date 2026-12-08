//! Explicit private local state. No default location and no stored permission grants.
use serde_json::Value;
use std::{fs::{self, OpenOptions}, io::{Read, Write}, path::{Path, PathBuf}};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
pub type Result<T> = std::result::Result<T, String>;
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
#[derive(Clone)]
pub struct State { root: PathBuf }
impl State {
    pub fn open(root: &Path) -> Result<Self> {
        // Reuse the history boundary: normalized, private, owned, outside Git, no symlink ancestors.
        crate::history::check_private_dir(root)?;
        Ok(Self { root: root.to_owned() })
    }
    fn path(&self, name: &str) -> Result<PathBuf> {
        if !["github-v1.json", "agent-v1.json", "engineering-v1.json"].contains(&name) {
            return Err("unknown state namespace".into());
        }
        Ok(self.root.join(name))
    }
    pub fn read(&self, name: &str) -> Result<Option<Value>> {
        Self::open(&self.root)?;
        let path = self.path(name)?;
        let meta = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        if !meta.is_file() || meta.nlink() != 1 || meta.mode() & 0o777 != 0o600
            || meta.uid() != fs::metadata("/proc/self").map_err(|e| e.to_string())?.uid() {
            return Err("unsafe state file: require owned regular file, one link, mode 0600".into());
        }
        let mut bytes = Vec::new();
        fs::File::open(path).map_err(|e| e.to_string())?.take((MAX_BYTES+1) as u64)
            .read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES { return Err("state exceeds 2 MiB".into()); }
        serde_json::from_slice(&bytes).map(Some).map_err(|_| "invalid state JSON".into())
    }
    pub fn write(&self, name: &str, value: &Value) -> Result<()> {
        self.update(name, |_| Ok(value.clone())).map(|_| ())
    }
    pub fn update(&self, name: &str, update: impl FnOnce(Option<Value>) -> Result<Value>) -> Result<Value> {
        Self::open(&self.root)?;
        let path = self.path(name)?;
        let lock = path.with_extension("lock");
        fs::create_dir(&lock).map_err(|_| "state busy; inspect stale lock manually")?;
        struct Lock(PathBuf);
        impl Drop for Lock { fn drop(&mut self) { let _ = fs::remove_dir(&self.0); } }
        let _lock = Lock(lock);
        let value = update(self.read(name)?)?;
        let bytes = serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_BYTES { return Err("state exceeds 2 MiB".into()); }
        let pending = path.with_extension("pending");
        let mut file = OpenOptions::new().write(true).create_new(true).mode(0o600)
            .open(&pending).map_err(|e| e.to_string())?;
        file.write_all(&bytes).and_then(|_| file.sync_all()).and_then(|_| fs::rename(&pending, &path))
            .and_then(|_| fs::File::open(&self.root)?.sync_all()).map_err(|_| "state write uncertain; inspect before retrying")?;
        Ok(value)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    #[test]
    fn private_atomic_restart_and_fail_closed() {
        let root = std::path::PathBuf::from("/tmp").join(format!("curio-state-{}",std::process::id()));
        fs::create_dir(&root).unwrap(); fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
        let s = State::open(&root).unwrap();
        let v = serde_json::json!({"schema":1}); s.write("agent-v1.json", &v).unwrap();
        assert_eq!(State::open(&root).unwrap().read("agent-v1.json").unwrap(),Some(v.clone()));
        assert!(s.write("../escape", &v).is_err());
        fs::create_dir(root.join("agent-v1.lock")).unwrap(); assert!(s.write("agent-v1.json", &v).is_err());
        fs::remove_dir(root.join("agent-v1.lock")).unwrap();
        fs::set_permissions(root.join("agent-v1.json"),fs::Permissions::from_mode(0o644)).unwrap();
        assert!(s.read("agent-v1.json").is_err()); assert!(s.write("agent-v1.json", &v).is_err());
        fs::remove_file(root.join("agent-v1.json")).unwrap();
        std::os::unix::fs::symlink("missing",root.join("agent-v1.json")).unwrap();
        assert!(s.write("agent-v1.json", &v).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
