//! Ephemeral loopback rooms. No repository access, persistence, or trusted identities.
use std::{collections::{HashMap, VecDeque}, io::{self, Read, Write, BufRead}, net::{SocketAddr, TcpListener, TcpStream}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}}, thread, time::{Duration, Instant}};

pub const MAX_FRAME: usize = 8192;
pub const MAX_MESSAGE: usize = 1024;
pub const MAX_CLIENTS: usize = 16;
const MAX_QUEUE: usize = 32;
const TIMEOUT: Duration = Duration::from_secs(5);
fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidInput, "invalid or oversized local protocol input") }

pub fn loopback(addr: SocketAddr) -> io::Result<SocketAddr> {
    if !addr.ip().is_loopback() { return Err(io::Error::new(io::ErrorKind::PermissionDenied, "non-loopback disabled: authentication and transport security are not implemented")); }
    Ok(addr)
}
pub fn write_frame(stream: &mut TcpStream, value: &str) -> io::Result<()> {
    if value.len() > MAX_FRAME { return Err(invalid()); }
    stream.write_all(&(value.len() as u32).to_be_bytes())?;
    stream.write_all(value.as_bytes())
}
pub fn read_frame(stream: &mut TcpStream) -> io::Result<String> {
    let mut header = [0; 4];
    stream.read_exact(&mut header[..1])?;
    let deadline = Instant::now() + TIMEOUT;
    read_deadline(stream, &mut header[1..], deadline)?;
    let size = u32::from_be_bytes(header) as usize;
    if size > MAX_FRAME { return Err(invalid()); }
    let mut bytes = vec![0; size];
    read_deadline(stream, &mut bytes, deadline)?;
    String::from_utf8(bytes).map_err(|_| invalid())
}
fn read_deadline(stream: &mut TcpStream, mut bytes: &mut [u8], deadline: Instant) -> io::Result<()> {
    while !bytes.is_empty() {
        let remaining = deadline.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())
            .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "frame deadline exceeded"))?;
        stream.set_read_timeout(Some(remaining))?;
        let count = stream.read(bytes)?;
        if count == 0 { return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "incomplete frame")); }
        bytes = &mut bytes[count..];
    }
    Ok(())
}
// ASCII output avoids ANSI, C0/C1, bidi, invisible formatting and forged lines.
pub fn terminal_safe(s: &str) -> String {
    s.chars().flat_map(|c| if c.is_ascii_graphic() || c == ' ' { c.to_string() } else { c.escape_unicode().to_string() }.chars().collect::<Vec<_>>()).collect()
}
struct Session { room: Option<String>, queue: VecDeque<String> }
#[derive(Default)]
struct State { next: u64, sessions: HashMap<u64, Session> }
fn request(state: &mut State, id: u64, input: &str) -> String {
    if let Some(room) = input.strip_prefix("JOIN ") {
        if room.is_empty() || room.len() > 64 || !room.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) { return "ERR room must be 1-64 ASCII letters, digits, hyphens or underscores".into(); }
        let session = state.sessions.get_mut(&id).unwrap();
        session.room = Some(room.into());
        session.queue.clear();
        return format!("OK joined {room}");
    }
    if let Some(message) = input.strip_prefix("SEND ") {
        if message.is_empty() || message.len() > MAX_MESSAGE || message.chars().any(|c| c.is_control()) { return "ERR invalid message (1-1024 bytes, no control characters)".into(); }
        let Some(room) = state.sessions[&id].room.clone() else { return "ERR join a room first".into(); };
        // Atomic backpressure: never silently discard or partially deliver a message.
        if state.sessions.values().any(|s| s.room.as_ref() == Some(&room) && s.queue.len() >= MAX_QUEUE) { return "ERR room inbox full; read pending messages".into(); }
        for session in state.sessions.values_mut().filter(|s| s.room.as_ref() == Some(&room)) { session.queue.push_back(format!("MESSAGE {id} {message}")); }
        return "OK sent".into();
    }
    match input {
        "READ" => state.sessions.get_mut(&id).unwrap().queue.pop_front().unwrap_or_else(|| "EMPTY".into()),
        "QUIT" => "BYE".into(),
        _ => "ERR expected JOIN, SEND, READ or QUIT".into(),
    }
}

/// Bind before spawning; port zero provides deterministic isolated test listeners.
pub fn bind(addr: SocketAddr) -> io::Result<TcpListener> { TcpListener::bind(loopback(addr)?) }
pub fn serve(listener: TcpListener, stop: Arc<AtomicBool>) -> io::Result<()> {
    loopback(listener.local_addr()?)?;
    listener.set_nonblocking(true)?;
    let state = Arc::new(Mutex::new(State::default()));
    let mut workers: Vec<thread::JoinHandle<()>> = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        // Reap completed workers; both active sessions and retained handles are bounded.
        let mut i = 0;
        while i < workers.len() { if workers[i].is_finished() { let _ = workers.swap_remove(i).join(); } else { i += 1; } }
        match listener.accept() {
            Ok((mut stream, peer)) => {
                if !peer.ip().is_loopback() || workers.len() >= MAX_CLIENTS { continue; }
                stream.set_read_timeout(Some(TIMEOUT))?;
                stream.set_write_timeout(Some(TIMEOUT))?;
                let mut shared = state.lock().unwrap();
                shared.next += 1;
                let id = shared.next;
                shared.sessions.insert(id, Session { room: None, queue: VecDeque::new() });
                drop(shared);
                let state = Arc::clone(&state);
                workers.push(thread::spawn(move || {
                    if write_frame(&mut stream, &format!("SESSION {id}")).is_ok() {
                        loop {
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(300)));
                            let Ok(input) = read_frame(&mut stream) else { break; };
                            let output = request(&mut state.lock().unwrap(), id, &input);
                            if write_frame(&mut stream, &output).is_err() || input == "QUIT" { break; }
                        }
                    }
                    state.lock().unwrap().sessions.remove(&id);
                }));
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(5)),
            Err(e) => return Err(e),
        }
    }
    // CLI exits via Ctrl-C; test callers close clients before stopping.
    for worker in workers { let _ = worker.join(); }
    Ok(())
}

pub fn client(addr: SocketAddr) -> io::Result<()> {
    let mut stream = TcpStream::connect_timeout(&loopback(addr)?, TIMEOUT)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    println!("{}", terminal_safe(&read_frame(&mut stream)?));
    println!("/join ROOM, /send MESSAGE, /read, /quit. Rooms are public to local clients; no repository data is loaded. Idle sessions expire after 5 minutes; use /read or reconnect.");
    let stdin = io::stdin();
    let mut stdin = stdin.lock();
    loop {
        // take() prevents an arbitrarily long stdin line allocating unbounded memory.
        let mut bytes = Vec::new();
        let count = (&mut stdin).take((MAX_MESSAGE + 16) as u64).read_until(b'\n', &mut bytes)?;
        if count == 0 { break; }
        if !bytes.ends_with(b"\n") { return Err(invalid()); }
        bytes.pop();
        if bytes.last() == Some(&b'\r') { bytes.pop(); }
        let line = String::from_utf8(bytes).map_err(|_| invalid())?;
        let request = if let Some(room) = line.strip_prefix("/join ") { format!("JOIN {room}") }
            else if let Some(message) = line.strip_prefix("/send ") { format!("SEND {message}") }
            else if line == "/read" { "READ".into() }
            else if line == "/quit" { "QUIT".into() }
            else { println!("Unknown command. Use /join, /send, /read or /quit."); continue; };
        write_frame(&mut stream, &request)?;
        println!("{}", terminal_safe(&read_frame(&mut stream)?));
        if request == "QUIT" { break; }
    }
    Ok(())
}
