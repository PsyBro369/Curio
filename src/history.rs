//! Opt-in offline records. No source text, provider calls, or execution capabilities.
use serde_json::{json, Value};
use std::{fs::{self, OpenOptions}, io::{Read, Write}, path::{Component, Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
pub const MAX_RECORDS: usize = 100;
pub const MAX_BYTES: usize = 65536;
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String { e.to_string() }
fn keys(v: &Value, expected: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != expected.len() || expected.iter().any(|k| !o.contains_key(*k)) { return Err("unexpected or missing fields (raw source and arbitrary text are not accepted)".into()); } Ok(())
}
fn token(v: &Value, max: usize) -> Result<&str> {
    let s = v.as_str().ok_or("expected string")?;
    if s.is_empty() || s.len() > max || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b)) { return Err("invalid identifier".into()); } Ok(s)
}
/// Contract v1: only bounded identifiers and references, never source or instructions.
pub fn validate(v: &Value) -> Result<()> {
    keys(v, &["schema", "repositories", "evidence"])?;
    if v["schema"] != 1 { return Err("unsupported schema".into()); }
    let repos = v["repositories"].as_array().ok_or("expected repositories")?;
    if repos.len() != 2 { return Err("exactly two repositories required: target, candidate".into()); }
    for r in repos {
        keys(r, &["repository", "revision"])?;
        let name = token(&r["repository"], 200)?;
        if name.split('/').count() != 2 || name.split('/').any(|s| s.is_empty() || s == "." || s == "..") { return Err("expected owner/repository".into()); }
        let sha = token(&r["revision"], 64)?;
        if ![40,64].contains(&sha.len()) || !sha.bytes().all(|b| b.is_ascii_hexdigit()) { return Err("immutable full commit SHA required".into()); }
    }
    let evidence = v["evidence"].as_array().ok_or("expected evidence array")?;
    if evidence.len() > 128 { return Err("maximum 128 references".into()); }
    for e in evidence {
        keys(e, &["repository_index", "path", "line", "kind", "signal"])?;
        if !matches!(e["repository_index"].as_u64(), Some(0 | 1)) { return Err("invalid repository index".into()); }
        let p = token(&e["path"], 240)?;
        if p.starts_with('/') || p.split('/').any(|s| s.is_empty() || s == "." || s == "..") { return Err("invalid evidence path".into()); }
        if !matches!(e["line"].as_u64(), Some(1..=1_000_000)) { return Err("invalid line".into()); }
        if !["source", "dependency", "configuration", "documentation"].contains(&e["kind"].as_str().unwrap_or("")) { return Err("invalid evidence kind".into()); }
        if !["tests", "ci", "packaging", "documentation", "license", "capability"].contains(&e["signal"].as_str().unwrap_or("")) { return Err("invalid signal".into()); }
    } Ok(())
}
/// Provider-neutral planning-only interface. Implementations receive validated references.
/// LocalPlanner remains offline; provider transport has a separate explicit consent boundary.
pub trait PersonalAgent { fn plan(&self, comparison: &Value) -> Result<Value>; }
pub struct LocalPlanner;
impl PersonalAgent for LocalPlanner {
    fn plan(&self, comparison: &Value) -> Result<Value> {
        validate(comparison)?;
        let steps: Vec<_> = comparison["evidence"].as_array().unwrap().iter().enumerate().map(|(i,e)| json!({"action": match e["kind"].as_str().unwrap() { "dependency" => "Review dependency scope and actual usage", "source" => "Trace callers and tests; lexical evidence is unverified", _ => "Verify context against implementation" }, "evidence_ref": i})).collect();
        Ok(json!({"contract":1,"planner":"deterministic-local-v1","execution_allowed":false,"transfer_allowed":false,"comparison":comparison,"steps":steps,"required_reviews":["Verify license compatibility and attribution", "Define scoped changes and validation", "Obtain separate approval before any execution"],"status":"proposal-only"}))
    }
}
fn bounded_read(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new(); fs::File::open(path).map_err(err)?.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(err)?;
    if bytes.len() > MAX_BYTES { return Err("record/input exceeds 65536 bytes".into()); } Ok(bytes)
}
fn safe_path(path: &Path) -> Result<()> {
    if !path.is_absolute() || path.components().any(|c| !matches!(c, Component::RootDir | Component::Normal(_))) { return Err("use an absolute normalized data directory".into()); }
    for ancestor in path.ancestors() {
        if ancestor.join(".git").exists() || (ancestor.join("HEAD").is_file() && ancestor.join("objects").is_dir() && ancestor.join("refs").is_dir()) { return Err("data directory must be outside git worktrees".into()); }
        if let Ok(m) = fs::symlink_metadata(ancestor) { if m.file_type().is_symlink() || !m.is_dir() { return Err("symlink/non-directory path rejected".into()); } }
    } Ok(())
}
fn validate_record(r: &Value) -> Result<()> {
    keys(r, &["id", "schema", "kind", "created_unix_ns", "payload"])?;
    let id = r["id"].as_str().ok_or("invalid record ID")?;
    if id.is_empty() || id.len() > 40 || !id.bytes().all(|b| b.is_ascii_digit()) || r["created_unix_ns"] != id || r["schema"] != 1 { return Err("invalid immutable metadata".into()); }
    match r["kind"].as_str() {
        Some("comparison") => validate(&r["payload"]),
        Some("proposal") => {
            let expected = LocalPlanner.plan(&r["payload"]["comparison"])?;
            if expected != r["payload"] { return Err("invalid local proposal".into()); } Ok(())
        },
        _ => Err("invalid record kind".into())
    }
}
pub struct Store { root: PathBuf }
impl Store {
    pub fn open(data: &Path) -> Result<Self> {
        safe_path(data)?;
        if !data.is_dir() { return Err("select an existing local data directory".into()); }
        #[cfg(unix)] {
            let m = fs::metadata(data).map_err(err)?;
            if m.uid() != fs::metadata("/proc/self").map_err(err)?.uid() || m.mode() & 0o022 != 0 {
                return Err("data directory must be user-owned and not group/world writable".into());
            }
        }
        let root = data.join("curio-history-v1");
        #[cfg(not(unix))] { let _ = root; return Err("history currently requires Unix permissions".into()); }
        #[cfg(unix)] {
            if !root.exists() { let mut b = fs::DirBuilder::new(); b.mode(0o700); b.create(&root).map_err(err)?; }
            let m = fs::symlink_metadata(&root).map_err(err)?;
            let uid = fs::metadata("/proc/self").map_err(err)?.uid();
            if !m.is_dir() || m.file_type().is_symlink() || m.mode() & 0o777 != 0o700 || m.uid() != uid { return Err("store must be owned by current user with mode 0700".into()); }
            Ok(Self { root })
        }
    }
    fn transaction<T>(&self, f: impl FnOnce(&mut Vec<Value>) -> Result<T>) -> Result<T> {
        let lock = self.root.join("lock");
        fs::create_dir(&lock).map_err(|_| "history busy; stale lock requires manual review/removal".to_string())?;
        struct Lock(PathBuf); impl Drop for Lock { fn drop(&mut self) { let _ = fs::remove_dir(&self.0); } }
        let _lock = Lock(lock);
        let path = self.root.join("records.json");
        let mut records: Vec<Value> = if fs::symlink_metadata(&path).is_ok() {
            let m = fs::symlink_metadata(&path).map_err(err)?;
            #[cfg(unix)] if !m.is_file() || m.nlink() != 1 || m.permissions().mode() & 0o777 != 0o600 { return Err("unsafe records file".into()); }
            serde_json::from_slice(&bounded_read(&path)?).map_err(err)?
        } else { Vec::new() };
        if records.len() > MAX_RECORDS { return Err("record count exceeded".into()); }
        for record in &records { validate_record(record)?; }
        let old = records.clone(); let result = f(&mut records)?;
        if records != old {
            let bytes = serde_json::to_vec_pretty(&records).map_err(err)?;
            if records.len() > MAX_RECORDS || bytes.len() > MAX_BYTES { return Err("history full: delete explicitly (100 records / 65536 total bytes)".into()); }
            let temp = self.root.join("records.pending");
            let mut options = OpenOptions::new(); options.write(true).create_new(true);
            #[cfg(unix)] options.mode(0o600);
            let mut file = options.open(&temp).map_err(err)?;
            let write = (|| { file.write_all(&bytes)?; file.sync_all()?; fs::rename(&temp, &path)?; fs::File::open(&self.root)?.sync_all() })();
            if write.is_err() { let _ = fs::remove_file(&temp); } write.map_err(err)?;
        } Ok(result)
    }
    pub fn save(&self, kind: &str, comparison: Value) -> Result<Value> {
        validate(&comparison)?;
        let payload = match kind { "comparison" => comparison, "proposal" => LocalPlanner.plan(&comparison)?, _ => return Err("expected comparison or proposal".into()) };
        self.transaction(|records| {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?.as_nanos().to_string();
            if records.iter().any(|r| r["id"] == now) { return Err("ID collision; retry explicitly".into()); }
            let record = json!({"id":now,"schema":1,"kind":kind,"created_unix_ns":now,"payload":payload});
            records.push(record.clone()); Ok(record)
        })
    }
    pub fn list(&self) -> Result<Value> { self.transaction(|r| Ok(Value::Array(r.iter().map(|v| json!({"id":v["id"],"kind":v["kind"],"created_unix_ns":v["created_unix_ns"]})).collect()))) }
    pub fn show(&self, id: &str, delete: bool) -> Result<Value> {
        if id.is_empty() || id.len() > 40 || !id.bytes().all(|b| b.is_ascii_digit()) { return Err("invalid record id".into()); }
        self.transaction(|r| { let i = r.iter().position(|v| v["id"] == id).ok_or("record not found")?; if delete { Ok(r.remove(i)) } else { Ok(r[i].clone()) } })
    }
}
/// New exports require an explicitly selected private local directory outside git.
pub fn check_export_path(path: &Path) -> Result<()> {
    let parent = path.parent().ok_or("missing export directory")?;
    check_private_dir(parent)?;
    if path.file_name().is_none() || fs::symlink_metadata(path).is_ok() { return Err("export exists or has no filename".into()); }
    Ok(())
}
pub(crate) fn check_private_dir(parent: &Path) -> Result<()> {
    safe_path(parent)?;
    if !parent.is_dir() { return Err("existing export directory required".into()); }
    #[cfg(unix)] {
        let m = fs::metadata(parent).map_err(err)?;
        if m.uid() != fs::metadata("/proc/self").map_err(err)?.uid() || m.mode() & 0o077 != 0 {
            return Err("export directory must be user-owned with private permissions".into());
        }
    }
    #[cfg(not(unix))] return Err("export requires Unix permissions".into());
    Ok(())
}
fn write_new(path: &Path, value: &Value) -> Result<()> {
    validate(value)?;
    let bytes = serde_json::to_vec_pretty(value).map_err(err)?;
    if bytes.len() > MAX_BYTES { return Err("export exceeds 65536 bytes".into()); }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] options.mode(0o600);
    let mut file = options.open(path).map_err(err)?;
    // A failed write may leave an incomplete file: never retry or overwrite it.
    file.write_all(&bytes).map_err(err)?;
    file.sync_all().map_err(err)
}
pub fn export_new(path: &Path, value: &Value) -> Result<()> {
    check_export_path(path)?;
    write_new(path, value)
}
fn comparison_input(value: &Value) -> Result<&Value> {
    if value.get("payload").is_some() {
        validate_record(value)?;
        match value["kind"].as_str() {
            Some("comparison") => Ok(&value["payload"]),
            Some("proposal") => Ok(&value["payload"]["comparison"]),
            _ => Err("unsupported record".into()),
        }
    } else { validate(value)?; Ok(value) }
}
/// Load a bounded saved comparison or validated history envelope, never source files.
pub fn load_comparison(path: &Path) -> Result<Value> {
    if !fs::symlink_metadata(path).map_err(err)?.is_file() {
        return Err("saved evidence must be a regular file, not a symlink or device".into());
    }
    let v = serde_json::from_slice(&bounded_read(path)?).map_err(err)?;
    Ok(comparison_input(&v)?.clone())
}
pub fn cli(args: &[String]) -> Result<String> {
    if args.first().map(String::as_str) == Some("plan") && args.len() == 2 {
        let v: Value = serde_json::from_slice(&bounded_read(Path::new(&args[1]))?).map_err(err)?;
        return serde_json::to_string_pretty(&LocalPlanner.plan(comparison_input(&v)?)?).map_err(err);
    }
    if args.len() < 4 || args[0] != "history" || args[1] != "--data-dir" { return Err("Usage: history --data-dir ABS_DIR save comparison|proposal INPUT.json | list | show ID | delete ID; or plan INPUT.json".into()); }
    // Validate arguments before creating the store.
    let command = args[3].as_str();
    if !matches!((command,args.len()), ("save",6) | ("list",4) | ("show",5) | ("delete",5)) { return Err("invalid history command/arguments".into()); }
    let input = if command == "save" { let v = serde_json::from_slice(&bounded_read(Path::new(&args[5]))?).map_err(err)?; validate(&v)?; Some(v) } else { None };
    let store = Store::open(Path::new(&args[2]))?;
    let result = match command { "save" => store.save(&args[4], input.unwrap())?, "list" => store.list()?, "show" => store.show(&args[4],false)?, "delete" => { store.show(&args[4],true)?; json!({"deleted":args[4]}) }, _ => unreachable!() };
    serde_json::to_string_pretty(&result).map_err(err)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    fn fixture() -> Value { json!({"schema":1,"repositories":[{"repository":"me/project","revision":"a".repeat(40)},{"repository":"peer/project","revision":"b".repeat(40)}],"evidence":[{"repository_index":1,"path":"src/lib.rs","line":12,"kind":"source","signal":"capability"}]}) }
    #[test]
    fn exclusive_export_and_saved_evidence_planning() {
        let path = std::env::current_dir().unwrap().join("target").join(format!("export-test-{}.json",std::process::id()));
        write_new(&path,&fixture()).unwrap();
        let before=fs::read(&path).unwrap();
        assert!(write_new(&path,&fixture()).is_err());
        assert_eq!(fs::read(&path).unwrap(),before);
        assert_eq!(fs::metadata(&path).unwrap().mode() & 0o777,0o600);
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("missing", &path).unwrap();
        assert!(write_new(&path,&fixture()).is_err());
        fs::remove_file(&path).unwrap();
        let record=json!({"id":"123","schema":1,"created_unix_ns":"123","kind":"comparison","payload":fixture()});
        assert_eq!(LocalPlanner.plan(comparison_input(&record).unwrap()).unwrap(),LocalPlanner.plan(&fixture()).unwrap());
    }
    #[test]
    fn contract_and_determinism() {
        let v = fixture();
        assert_eq!(LocalPlanner.plan(&v).unwrap(), LocalPlanner.plan(&v).unwrap());
        assert_eq!(LocalPlanner.plan(&v).unwrap()["steps"][0]["evidence_ref"], 0);
        for (pointer, bad) in [("/repositories/0/revision",json!("main")), ("/evidence/0/path",json!("../secret")), ("/evidence/0/line",json!(0)), ("/evidence/0/kind",json!("execute"))] {
            let mut v = v.clone(); *v.pointer_mut(pointer).unwrap() = bad; assert!(validate(&v).is_err());
        }
        let mut raw = v.clone(); raw["source"] = json!("secret"); assert!(validate(&raw).is_err());
        let mut many = v.clone(); many["evidence"] = json!(vec![v["evidence"][0].clone();129]); assert!(validate(&many).is_err());
        assert!(safe_path(Path::new("relative")).is_err());
        assert!(safe_path(&std::env::current_dir().unwrap()).is_err());
        assert!(safe_path(Path::new("/tmp/../data")).is_err());
    }
    #[test]
    fn durable_atomic_bounded_private_history() {
        // Internal storage fixture stays inside the repo. Public open rejects git paths.
        let root = std::env::current_dir().unwrap().join("target").join(format!("history-test-{}",std::process::id()));
        fs::create_dir(&root).unwrap(); fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        struct Cleanup(PathBuf); impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Cleanup(root.clone());
        let store = Store { root: root.clone() };
        let saved = store.save("comparison", fixture()).unwrap();
        let id = saved["id"].as_str().unwrap();
        assert_eq!(Store { root: root.clone() }.show(id,false).unwrap(), saved);
        let proposal = store.save("proposal", fixture()).unwrap();
        assert_eq!(store.list().unwrap().as_array().unwrap().len(),2);
        assert_eq!(fs::metadata(root.join("records.json")).unwrap().mode() & 0o777,0o600);
        let before = fs::read(root.join("records.json")).unwrap();
        fs::create_dir(root.join("lock")).unwrap(); assert!(store.save("comparison",fixture()).is_err()); fs::remove_dir(root.join("lock")).unwrap();
        assert!(store.transaction(|r| { r.extend(vec![saved.clone();MAX_RECORDS]); Ok(()) }).is_err());
        assert!(store.transaction(|r| { r.push(json!("x".repeat(MAX_BYTES))); Ok(()) }).is_err());
        assert_eq!(fs::read(root.join("records.json")).unwrap(),before);
        assert!(!root.join("records.pending").exists());
        assert_eq!(store.show(id,true).unwrap(),saved); assert!(store.show(id,false).is_err());
        store.show(proposal["id"].as_str().unwrap(),true).unwrap();
        assert_eq!(store.list().unwrap(),json!([]));
        fs::set_permissions(root.join("records.json"),fs::Permissions::from_mode(0o644)).unwrap(); assert!(store.list().is_err());
        fs::remove_file(root.join("records.json")).unwrap();
        std::os::unix::fs::symlink("missing",root.join("records.json")).unwrap();
        // Dangling symlinks must never be replaced by a save.
        assert!(store.save("comparison",fixture()).is_err());
    }
}
