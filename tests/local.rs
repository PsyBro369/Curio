use curio::local::*;
use std::{io::Write, net::TcpStream, sync::{Arc, atomic::{AtomicBool, Ordering}}, thread, time::Duration};
struct Server { addr: std::net::SocketAddr, stop: Arc<AtomicBool>, worker: Option<thread::JoinHandle<std::io::Result<()>>> }
impl Server {
    fn new() -> Self {
        let listener = bind("127.0.0.1:0".parse().unwrap()).unwrap();
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        Self { addr, stop, worker: Some(thread::spawn(move || serve(listener, flag))) }
    }
    fn connect(&self) -> (TcpStream, String) {
        let mut stream = TcpStream::connect(self.addr).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let greeting = read_frame(&mut stream).unwrap();
        (stream, greeting)
    }
}
impl Drop for Server { fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); self.worker.take().unwrap().join().unwrap().unwrap(); } }
fn command(stream: &mut TcpStream, input: &str) -> String { write_frame(stream, input).unwrap(); read_frame(stream).unwrap() }
#[test]
fn two_sessions_rooms_delivery_and_bounds() {
    let server = Server::new();
    let (mut a, aid) = server.connect();
    let (mut b, bid) = server.connect();
    assert_ne!(aid, bid);
    assert!(command(&mut a, "SEND hello").starts_with("ERR"));
    assert!(command(&mut a, "JOIN ../private").starts_with("ERR"));
    assert_eq!(command(&mut a, "JOIN demo"), "OK joined demo");
    assert_eq!(command(&mut b, "JOIN elsewhere"), "OK joined elsewhere");
    assert_eq!(command(&mut a, "SEND isolated"), "OK sent");
    assert_eq!(command(&mut b, "READ"), "EMPTY");
    command(&mut a, "READ");
    command(&mut b, "JOIN demo");
    assert_eq!(command(&mut a, "SEND hello"), "OK sent");
    assert_eq!(command(&mut b, "READ"), format!("MESSAGE {} hello", aid.strip_prefix("SESSION ").unwrap()));
    command(&mut a, "READ");
    assert_eq!(command(&mut b, "SEND reply"), "OK sent");
    assert_eq!(command(&mut a, "READ"), format!("MESSAGE {} reply", bid.strip_prefix("SESSION ").unwrap()));
    command(&mut b, "READ");
    assert!(command(&mut a, "SEND \x1b[2J").starts_with("ERR"));
    assert!(command(&mut a, &format!("SEND {}", "x".repeat(MAX_MESSAGE + 1))).starts_with("ERR"));
    for _ in 0..32 { assert_eq!(command(&mut a, "SEND queued"), "OK sent"); }
    assert!(command(&mut a, "SEND overflow").starts_with("ERR"));
    command(&mut a, "READ"); command(&mut b, "READ");
    assert_eq!(command(&mut b, "SEND recovered"), "OK sent");
    assert_eq!(command(&mut a, "QUIT"), "BYE");
    assert_eq!(command(&mut b, "QUIT"), "BYE");
}
#[test]
fn rejects_frames_and_unsafe_binds() {
    for addr in ["0.0.0.0:0", "192.168.1.2:0", "[::]:0", "[::ffff:127.0.0.1]:0"] { assert!(bind(addr.parse().unwrap()).is_err()); }
    let server = Server::new();
    let (mut a, _) = server.connect();
    a.write_all(&((MAX_FRAME + 1) as u32).to_be_bytes()).unwrap();
    assert!(read_frame(&mut a).is_err());
    let (mut b, _) = server.connect();
    b.write_all(&[0, 0, 0, 1, 255]).unwrap();
    assert!(read_frame(&mut b).is_err());
    assert_eq!(terminal_safe("hi\x1b\n\u{202e}"), "hi\\u{1b}\\u{a}\\u{202e}");
}
#[test]
fn client_cap() {
    let server = Server::new();
    let mut clients = Vec::new();
    for _ in 0..MAX_CLIENTS { clients.push(server.connect().0); }
    let mut extra = TcpStream::connect(server.addr).unwrap();
    extra.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    assert!(read_frame(&mut extra).is_err());
    for client in &mut clients { assert_eq!(command(client, "QUIT"), "BYE"); }
}
