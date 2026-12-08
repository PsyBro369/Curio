//! Bounded subprocess capture, no shell. Errors do not expose command output.
use std::{io::Read, process::{Command, Stdio}, thread, time::{Duration, Instant}};
pub fn output(command: &mut Command, timeout: Duration, limit: usize) -> Result<Vec<u8>, String> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "command unavailable".to_string())?;
    let stdout = child.stdout.take().unwrap();
    // Read at most limit+1; closing the pipe prevents unbounded output retention.
    let (tx,rx)=std::sync::mpsc::channel();
    thread::spawn(move || { let mut bytes=Vec::new(); let result=stdout.take((limit+1) as u64).read_to_end(&mut bytes).map(|_|bytes);let _=tx.send(result); });
    let start=Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(20)),
            _ => { let _=child.kill(); let _=child.wait(); return Err("command failed or deadline exceeded".into()); }
        }
    };
    // Git CLI commands used here do not intentionally launch background readers.
    if !status.success() { return Err("command failed; check service/authentication separately".into()); }
    let bytes=rx.recv_timeout(timeout.saturating_sub(start.elapsed())).map_err(|_| "command output deadline exceeded")?.map_err(|_| "command read failed")?;
    if bytes.len()>limit { return Err("command output limit exceeded".into()); }
    Ok(bytes)
}
