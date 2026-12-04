//! A small HTTP server on std only: JSON API, Server-Sent Events and the viewer page.
//! It binds to localhost by default; there is no authentication.

use crate::doc::Doc;
use crate::project::{Event, Project};
use crate::{render, script};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

const VIEWER: &str = include_str!("../web/viewer.html");
const MAX_BODY: usize = 1 << 20;
/// The most events one `/api/events` reply or one stream batch carries.
const MAX_PAGE: u64 = 5000;
/// Each connection is a thread; past this many the server answers 503 until one closes.
pub const MAX_CONNECTIONS: usize = 64;

/// Counts one live connection for as long as it exists.
struct Slot(Arc<AtomicUsize>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub struct Shared {
    pub proj: Mutex<Project>,
    pub cv: Condvar,
    last_cmd: Mutex<Instant>,
}

fn lock(sh: &Shared) -> MutexGuard<'_, Project> {
    sh.proj.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn serve(proj: Project, addr: &str, idle: Option<Duration>) -> io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    println!("pixel-draw viewer: http://{}/", listener.local_addr()?);
    if let Some(t) = idle {
        println!("stops after {}s without a command", t.as_secs());
    }
    serve_listener(listener, proj, idle)?;
    println!("idle timeout: project saved, server stopped");
    Ok(())
}

/// Serve until `idle` passes with no command (forever when None), then save the project and return.
pub fn serve_listener(listener: TcpListener, proj: Project, idle: Option<Duration>) -> io::Result<()> {
    let shared = Arc::new(Shared { proj: Mutex::new(proj), cv: Condvar::new(), last_cmd: Mutex::new(Instant::now()) });
    let stop = Arc::new(AtomicBool::new(false));
    let live = Arc::new(AtomicUsize::new(0));
    if let Some(idle) = idle {
        let (sh, stop, addr) = (Arc::clone(&shared), Arc::clone(&stop), listener.local_addr()?);
        thread::spawn(move || loop {
            let quiet = sh.last_cmd.lock().unwrap_or_else(|e| e.into_inner()).elapsed();
            if quiet >= idle {
                stop.store(true, Ordering::SeqCst);
                // Wake the accept loop so it sees the flag.
                let _ = TcpStream::connect(addr);
                return;
            }
            thread::sleep((idle - quiet).min(Duration::from_secs(1)));
        });
    }
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let Ok(stream) = stream else { continue };
        let slot = Slot(Arc::clone(&live));
        if live.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            // Take the request off the socket first, or closing it resets the reply away.
            let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
            let _ = read_req(&stream);
            let busy = json!({"error": "server busy: too many connections"});
            let _ = json_resp(&stream, "503 Service Unavailable", &busy);
            continue;
        }
        let sh = Arc::clone(&shared);
        thread::spawn(move || {
            let _ = handle(stream, &sh);
            drop(slot);
        });
    }
    lock(&shared).save();
    Ok(())
}

struct Req {
    method: String,
    path: String,
    query: HashMap<String, String>,
    body: String,
}

fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn read_req(stream: &TcpStream) -> io::Result<Option<Req>> {
    let mut r = BufReader::new(stream.try_clone()?);
    let mut first = String::new();
    if r.read_line(&mut first)? == 0 {
        return Ok(None);
    }
    let mut parts = first.split_whitespace();
    let (method, target) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("/").to_string());
    let mut len = 0usize;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                len = v.trim().parse().unwrap_or(0);
            }
        }
    }
    if len > MAX_BODY {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "body too large"));
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body)?;
    let (path, q) = target.split_once('?').unwrap_or((&target, ""));
    let query = q.split('&').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (url_decode(k), url_decode(v))).collect();
    Ok(Some(Req { method, path: path.to_string(), query, body: String::from_utf8_lossy(&body).into_owned() }))
}

fn respond(mut s: &TcpStream, status: &str, ctype: &str, body: &[u8]) -> io::Result<()> {
    write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    s.write_all(body)?;
    s.flush()
}

fn json_resp(s: &TcpStream, status: &str, v: &Value) -> io::Result<()> {
    respond(s, status, "application/json", v.to_string().as_bytes())
}

fn num(q: &HashMap<String, String>, k: &str) -> Option<u64> {
    q.get(k).and_then(|v| v.parse().ok())
}

fn valid_agent(a: &str) -> bool {
    !a.is_empty() && a.len() <= 32 && a.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
}

pub fn state_json(doc: &Doc, frame: usize, seq: u64, agents: &[String]) -> Value {
    let frame = frame.min(doc.frames.saturating_sub(1));
    json!({
        "w": doc.w, "h": doc.h, "frames": doc.frames, "frame": frame, "seq": seq,
        "palette": doc.palette.iter().map(|c| format!("#{:02x}{:02x}{:02x}{:02x}", c[0], c[1], c[2], c[3])).collect::<Vec<_>>(),
        "layers": doc.layers.iter().map(|l| json!({"name": l.name, "owner": l.owner, "visible": l.visible})).collect::<Vec<_>>(),
        "tags": doc.tags.iter().map(|t| json!({"name": t.name, "from": t.from, "to": t.to})).collect::<Vec<_>>(),
        "locks": doc.locks.iter().map(|l| json!({"owner": l.owner, "layer": doc.layers[l.layer].name, "x": l.x, "y": l.y, "w": l.w, "h": l.h})).collect::<Vec<_>>(),
        "pixels": doc.composite(frame),
        "agents": agents,
    })
}

fn handle(stream: TcpStream, sh: &Shared) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let Some(req) = read_req(&stream)? else { return Ok(()) };
    let s = &stream;
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => respond(s, "200 OK", "text/html; charset=utf-8", VIEWER.as_bytes()),
        ("GET", "/api/help") => respond(s, "200 OK", "text/plain; charset=utf-8", script::HELP.as_bytes()),
        ("GET", "/api/state") => {
            let p = lock(sh);
            let last = p.events.last().map_or(0, |e| e.seq);
            let upto = num(&req.query, "upto").filter(|&n| n < last);
            let past;
            let doc: &Doc = match upto {
                Some(n) => {
                    past = p.doc_at(n);
                    &past
                }
                None => &p.doc,
            };
            let v = state_json(doc, num(&req.query, "frame").unwrap_or(0) as usize, upto.unwrap_or(last), p.agents());
            drop(p);
            json_resp(s, "200 OK", &v)
        }
        ("GET", "/api/events") => {
            // since=N: everything after N. tail=M: the newest M. before=N&limit=M: M events older than N.
            let p = lock(sh);
            let total = p.total();
            let (after, upto) = if let Some(m) = num(&req.query, "tail") {
                (total.saturating_sub(m.min(MAX_PAGE)), total)
            } else if let Some(n) = num(&req.query, "before") {
                let end = n.saturating_sub(1).min(total);
                (end.saturating_sub(num(&req.query, "limit").unwrap_or(200).min(MAX_PAGE)), end)
            } else {
                let since = num(&req.query, "since").unwrap_or(0);
                (since, since.saturating_add(MAX_PAGE))
            };
            let v: Vec<Value> = p.range(after, upto).iter().map(Event::to_json).collect();
            drop(p);
            json_resp(s, "200 OK", &json!({"events": v, "total": total}))
        }
        ("GET", "/api/png") => {
            let p = lock(sh);
            let last = p.events.last().map_or(0, |e| e.seq);
            let doc = match num(&req.query, "upto").filter(|&n| n < last) {
                Some(n) => p.doc_at(n),
                None => p.doc.clone(),
            };
            drop(p);
            let frame = (num(&req.query, "frame").unwrap_or(0) as usize).min(doc.frames - 1);
            let zoom = num(&req.query, "zoom").unwrap_or(8) as u32;
            let grid = req.query.get("grid").is_some_and(|g| g == "1" || g == "true");
            match render::frame_png(&doc, frame, zoom, grid) {
                Ok(b) => respond(s, "200 OK", "image/png", &b),
                Err(e) => json_resp(s, "500 Internal Server Error", &json!({"error": e})),
            }
        }
        ("GET", "/api/ascii") => {
            let p = lock(sh);
            let region = req.query.get("region").and_then(|r| {
                let v: Vec<u32> = r.split(',').filter_map(|n| n.parse().ok()).collect();
                (v.len() == 4).then(|| [v[0], v[1], v[2], v[3]])
            });
            let text =
                render::ascii(&p.doc, (num(&req.query, "frame").unwrap_or(0) as usize).min(p.doc.frames - 1), region);
            drop(p);
            respond(s, "200 OK", "text/plain; charset=utf-8", text.as_bytes())
        }
        ("POST", "/api/cmd") => {
            *sh.last_cmd.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
            let agent = req.query.get("agent").map(String::as_str).unwrap_or("anon");
            if !valid_agent(agent) {
                return json_resp(
                    s,
                    "400 Bad Request",
                    &json!({"ok": false, "error": "agent must be 1-32 chars of letters, digits, _ - ."}),
                );
            }
            let evs = lock(sh).run(agent, &req.body);
            sh.cv.notify_all();
            let ok = evs.iter().all(|e| e.ok);
            json_resp(s, "200 OK", &json!({"ok": ok, "events": evs.iter().map(Event::to_json).collect::<Vec<_>>()}))
        }
        ("GET", "/api/stream") => stream_events(&stream, sh, num(&req.query, "since").unwrap_or(0)),
        _ => json_resp(s, "404 Not Found", &json!({"error": "not found"})),
    }
}

fn stream_events(mut s: &TcpStream, sh: &Shared, mut sent: u64) -> io::Result<()> {
    s.set_read_timeout(None)?;
    write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: keep-alive\r\n\r\n")?;
    s.flush()?;
    loop {
        let batch: Vec<Event> = {
            let mut g = lock(sh);
            loop {
                let b = g.range(sent, sent.saturating_add(MAX_PAGE));
                if !b.is_empty() {
                    break b;
                }
                let (g2, res) = sh.cv.wait_timeout(g, Duration::from_secs(15)).unwrap_or_else(|e| e.into_inner());
                g = g2;
                if res.timed_out() {
                    break Vec::new();
                }
            }
        };
        if batch.is_empty() {
            s.write_all(b": keepalive\n\n")?;
        }
        for e in batch {
            sent = e.seq;
            s.write_all(format!("data: {}\n\n", e.to_json()).as_bytes())?;
        }
        s.flush()?;
    }
}
