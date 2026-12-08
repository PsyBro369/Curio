use std::{io::{Read, Write}, net::TcpListener, process::Command, thread};
#[test]
fn explicit_cli_consent_and_offline_routing() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!("http://{}",listener.local_addr().unwrap());
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_curio")).args(args).env("PATH", "").output().unwrap();
    for args in [vec!["provider","status",&endpoint],vec!["provider","reason","docs/examples/comparison.json",&endpoint,"test"],vec!["provider","reason","README.md",&endpoint,"test","--consent-send-evidence"]] {
        assert!(!run(&args).status.success());
        assert_eq!(listener.accept().unwrap_err().kind(),std::io::ErrorKind::WouldBlock);
    }
    assert!(run(&["plan","docs/examples/comparison.json"]).status.success());
    assert_eq!(listener.accept().unwrap_err().kind(),std::io::ErrorKind::WouldBlock);
    listener.set_nonblocking(false).unwrap();
    let h = thread::spawn(move || {
        let (mut stream,_) = listener.accept().unwrap();
        stream.set_read_timeout(Some(std::time::Duration::from_secs(2))).unwrap();
        let mut header = Vec::new();
        while !header.ends_with(b"\r\n\r\n") { let mut b=[0]; stream.read_exact(&mut b).unwrap(); header.push(b[0]); }
        let header = String::from_utf8(header).unwrap();
        let n: usize = header.lines().find_map(|s|s.strip_prefix("Content-Length: ")).unwrap().parse().unwrap();
        let mut body=vec![0;n]; stream.read_exact(&mut body).unwrap();
        let body: serde_json::Value=serde_json::from_slice(&body).unwrap(); assert_eq!(body["model"],"fake:test");
        let response=r#"{"done":true,"response":"Review reference 0 manually."}"#;
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{}",response.len(),response).unwrap();
    });
    let out=run(&["provider","reason","docs/examples/comparison.json",&endpoint,"fake:test","--consent-send-evidence"]);
    assert!(out.status.success(),"{:?}",out);
    let value:serde_json::Value=serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["status"],"untrusted-advisory-only"); h.join().unwrap();
}
