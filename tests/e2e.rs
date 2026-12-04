use pixel_draw::{server, Project};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn http(addr: &str, method: &str, path: &str, body: &str) -> String {
    let mut s = TcpStream::connect(addr).unwrap();
    write!(
        s,
        "{method} {path} HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).unwrap();
    out.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default()
}

fn start() -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    thread::spawn(move || {
        let _ = server::serve_listener(l, Project::memory(), None);
    });
    addr
}

#[test]
fn two_agents_draw_through_the_server() {
    let addr = start();
    let r = http(
        &addr,
        "POST",
        "/api/cmd?agent=alice",
        "canvas 16 16\ncolor r #ff0000\nlayer add alice-art\nrect 2 2 4 4 r fill",
    );
    let v: serde_json::Value = serde_json::from_str(&r).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["events"].as_array().unwrap().len(), 4);
    let rect = &v["events"][3];
    assert_eq!(rect["patch"].as_array().unwrap().len(), 16, "pixel commands carry an exact patch");
    assert!(v["events"][2].get("patch").is_none(), "structural commands do not");

    // Bob may not draw on alice's layer.
    let r = http(&addr, "POST", "/api/cmd?agent=bob", "layer use alice-art\npx 0 0 r");
    let v: serde_json::Value = serde_json::from_str(&r).unwrap();
    assert_eq!(v["ok"], false);
    assert!(v["events"][1]["error"].as_str().unwrap().contains("owned by 'alice'"));

    // Bob works on his own layer.
    let r = http(&addr, "POST", "/api/cmd?agent=bob", "layer add bob-art\npx 10 10 r");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&r).unwrap()["ok"], true);

    let st: serde_json::Value = serde_json::from_str(&http(&addr, "GET", "/api/state", "")).unwrap();
    assert_eq!(st["w"], 16);
    assert_eq!(st["pixels"][2 * 16 + 2], 1);
    assert_eq!(st["pixels"][10 * 16 + 10], 1);
    assert_eq!(st["agents"], serde_json::json!(["alice", "bob"]));

    // Time travel: before the rect (event 4) the canvas is empty.
    let old: serde_json::Value = serde_json::from_str(&http(&addr, "GET", "/api/state?upto=3", "")).unwrap();
    assert_eq!(old["pixels"][2 * 16 + 2], 0);

    let evs: serde_json::Value = serde_json::from_str(&http(&addr, "GET", "/api/events?since=4", "")).unwrap();
    assert_eq!(evs["events"].as_array().unwrap().len(), 4);
    assert_eq!(evs["total"], 8);
    let tail: serde_json::Value = serde_json::from_str(&http(&addr, "GET", "/api/events?tail=2", "")).unwrap();
    assert_eq!(tail["events"][0]["seq"], 7);
    let older: serde_json::Value =
        serde_json::from_str(&http(&addr, "GET", "/api/events?before=6&limit=2", "")).unwrap();
    let seqs: Vec<u64> = older["events"].as_array().unwrap().iter().map(|e| e["seq"].as_u64().unwrap()).collect();
    assert_eq!(seqs, vec![4, 5]);
}

#[test]
fn rejects_bad_agent_names_and_unknown_routes() {
    let addr = start();
    let r = http(&addr, "POST", "/api/cmd?agent=bad%20name!", "canvas 4 4");
    assert!(r.contains("agent must be"));
    assert!(http(&addr, "GET", "/nope", "").contains("not found"));
    assert!(http(&addr, "GET", "/", "").contains("pixel-draw"));
}

#[test]
fn stream_delivers_new_events() {
    let addr = start();
    let mut s = TcpStream::connect(&addr).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    write!(s, "GET /api/stream?since=0 HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
    thread::sleep(Duration::from_millis(200));
    http(&addr, "POST", "/api/cmd?agent=a", "canvas 4 4");
    let mut got = String::new();
    let mut buf = [0u8; 1024];
    while !(got.contains("data:") && got.ends_with("\n\n")) {
        let n = s.read(&mut buf).unwrap();
        assert!(n > 0, "stream closed early");
        got.push_str(&String::from_utf8_lossy(&buf[..n]));
    }
    assert!(got.contains("text/event-stream"));
    assert!(got.contains("\"cmd\":\"canvas 4 4\""));
}

#[test]
fn connections_past_the_limit_get_503() {
    let addr = start();
    let streams: Vec<TcpStream> = (0..server::MAX_CONNECTIONS)
        .map(|_| {
            let mut s = TcpStream::connect(&addr).unwrap();
            write!(s, "GET /api/stream HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            s
        })
        .collect();
    assert!(http(&addr, "GET", "/", "").contains("server busy"));
    drop(streams);
}

#[test]
fn png_endpoint_returns_png() {
    let addr = start();
    http(&addr, "POST", "/api/cmd?agent=a", "canvas 4 4\ncolor r #ff0000\npx 1 1 r");
    let mut s = TcpStream::connect(&addr).unwrap();
    write!(s, "GET /api/png?zoom=4 HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).unwrap();
    let body = out.windows(4).position(|w| w == b"\r\n\r\n").map(|i| &out[i + 4..]).unwrap();
    assert_eq!(&body[1..4], b"PNG");
}

#[test]
fn idle_timeout_saves_the_project_and_stops() {
    let dir = std::env::temp_dir().join(format!("pxd-idle-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap().to_string();
    let p = Project::open(&dir).unwrap();
    let server = thread::spawn(move || server::serve_listener(l, p, Some(Duration::from_millis(400))));
    let r = http(&addr, "POST", "/api/cmd?agent=a", "canvas 8 8\ncolor red #ff0000\npx 1 1 red");
    assert!(r.contains("\"ok\":true"), "{r}");
    server.join().unwrap().unwrap();
    assert!(dir.join("snapshot.json").exists(), "shutdown writes the snapshot");
    assert!(TcpStream::connect(&addr).is_err(), "the listener is closed");
    let p = Project::open(&dir).unwrap();
    assert_ne!(p.doc.get(1, 1), 0, "the drawing survives a reopen");
    let _ = std::fs::remove_dir_all(&dir);
}
