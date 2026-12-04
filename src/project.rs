//! A project: the canvas plus the append-only log of who ran which command.

use crate::doc::{Change, Doc, DocSnap};
use crate::script;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, BufWriter, ErrorKind, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Pixels listed per event are capped so a big fill stays small on the wire.
pub const MAX_PIXELS: usize = 4096;
/// Pixel lists and patches are kept in memory only for this many recent events.
const DETAIL_WINDOW: usize = 5000;
/// A project on disk keeps this many newest events in memory; older ones are read from the log when asked for.
const EVENT_WINDOW: usize = 20_000;
/// One byte offset into the log is kept per this many events, so an old page is found without a scan.
const INDEX_STRIDE: u64 = 1024;
/// Events with more pixels than this are written to disk without the pixel list (the bbox stays).
const PERSIST_PIXELS: usize = 256;
/// A canvas checkpoint is kept every `interval` events so time travel replays a short tail.
const CHECKPOINT_START: u64 = 1000;
const MAX_CHECKPOINTS: usize = 64;
/// The newest checkpoint on disk, so opening a project replays only the events after it.
const SNAPSHOT: &str = "snapshot.json";
/// Held locked by the one process that may append to the log.
const LOCK: &str = ".lock";

/// Commands that change pixels and nothing else, so an event can carry an exact patch.
const PIXEL_COMMANDS: [&str; 15] = [
    "px", "line", "rect", "ellipse", "fill", "replace", "outline", "mirror", "dither", "gradient", "shift", "clear",
    "undo", "paste", "copy",
];

/// The canvas after event `seq`. `ts` and `cmd` tie it to that exact event in the log.
#[derive(Serialize, Deserialize)]
struct Snapshot {
    seq: u64,
    ts: u64,
    cmd: String,
    interval: u64,
    doc: DocSnap,
}

/// Write the snapshot to a temp file and rename it, so a crash never leaves a torn snapshot.
fn write_snapshot(dir: &Path, ev: &Event, interval: u64, doc: &Doc) {
    let snap = Snapshot { seq: ev.seq, ts: ev.ts, cmd: ev.cmd.clone(), interval, doc: doc.to_snap() };
    let Ok(bytes) = serde_json::to_vec(&snap) else { return };
    let tmp = dir.join(format!("{SNAPSHOT}.tmp"));
    let synced = File::create(&tmp).and_then(|mut f| f.write_all(&bytes).and_then(|()| f.sync_all()));
    if synced.is_ok() {
        let _ = fs::rename(tmp, dir.join(SNAPSHOT));
    }
}

fn read_snapshot(dir: &Path) -> Option<Snapshot> {
    serde_json::from_slice(&fs::read(dir.join(SNAPSHOT)).ok()?).ok()
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    pub seq: u64,
    pub ts: u64,
    pub agent: String,
    pub cmd: String,
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub layer: String,
    #[serde(default)]
    pub frame: usize,
    #[serde(default)]
    pub count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bbox: Option<[u32; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pixels: Vec<[u32; 2]>,
    /// `[x, y, flattened palette index]` for each changed pixel of `frame`. `Some` means applying
    /// it to the previous flattened frame gives the new one exactly; `None` means refetch the state.
    /// Live only: never written to the log.
    #[serde(skip)]
    pub patch: Option<Vec<[u32; 3]>>,
}

impl Event {
    /// One readable line, shared by the CLI and the logs.
    pub fn line(&self) -> String {
        match &self.error {
            None if self.count > 0 => {
                format!("#{} {} ok {} ({} px on {})", self.seq, self.agent, self.cmd, self.count, self.layer)
            }
            None => format!("#{} {} ok {}", self.seq, self.agent, self.cmd),
            Some(e) => format!("#{} {} FAILED {} -> {e}", self.seq, self.agent, self.cmd),
        }
    }

    /// The wire form: the event plus its live patch.
    pub fn to_json(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap_or_default();
        if let (Some(patch), Some(o)) = (&self.patch, v.as_object_mut()) {
            o.insert("patch".into(), serde_json::json!(patch));
        }
        v
    }
}

pub struct Project {
    pub dir: Option<PathBuf>,
    pub doc: Doc,
    /// The newest events; `base` older ones are only on disk (see `range` and `total`).
    pub events: Vec<Event>,
    base: u64,
    index: Vec<u64>,
    log_len: u64,
    log: Option<BufWriter<File>>,
    /// False for `open_read`: commands still run in memory but nothing is written to disk.
    writable: bool,
    _lock: Option<File>,
    checkpoints: Vec<(u64, Doc)>,
    interval: u64,
    agents: Vec<String>,
}

/// Split a script into statements: newlines and `;`, skipping blanks and `//` comments.
pub fn statements(script: &str) -> Vec<&str> {
    script.lines().flat_map(|l| l.split(';')).map(str::trim).filter(|s| !s.is_empty() && !s.starts_with("//")).collect()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

impl Project {
    pub fn memory() -> Project {
        Project {
            dir: None,
            doc: Doc::new(32, 32),
            events: Vec::new(),
            base: 0,
            index: Vec::new(),
            log_len: 0,
            log: None,
            writable: true,
            _lock: None,
            checkpoints: Vec::new(),
            interval: CHECKPOINT_START,
            agents: Vec::new(),
        }
    }

    /// Open a project directory for writing, creating it if missing. Only one process may hold it open.
    /// A torn last line (a crash mid-write) is dropped and trimmed from the file.
    pub fn open(dir: &Path) -> Result<Project, String> {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        let lock = File::create(dir.join(LOCK)).map_err(|e| format!("cannot create the lock file: {e}"))?;
        // A filesystem without lock support still opens; only a lock held elsewhere refuses.
        if let Err(TryLockError::WouldBlock) = lock.try_lock() {
            return Err(format!(
                "{} is open in another pxd process (a running `pxd serve`?); send commands with `pxd send`",
                dir.display()
            ));
        }
        let mut p = Project::load(dir, true)?;
        p._lock = Some(lock);
        Ok(p)
    }

    /// Open a project to read it: no lock, and nothing on disk changes. Safe while a server has it open.
    pub fn open_read(dir: &Path) -> Result<Project, String> {
        Project::load(dir, false)
    }

    /// Replay the log after the snapshot, or from the start when the snapshot does not match the log.
    fn load(dir: &Path, write: bool) -> Result<Project, String> {
        if let Some(snap) = read_snapshot(dir) {
            if let Some(p) = Project::replay(dir, write, Some(snap))? {
                return Ok(p);
            }
        }
        Project::replay(dir, write, None)?.ok_or_else(|| "cannot replay the log".to_string())
    }

    /// One streaming pass over the log. `None` means `snap` is not a state of this log.
    fn replay(dir: &Path, write: bool, mut snap: Option<Snapshot>) -> Result<Option<Project>, String> {
        let path = dir.join("events.jsonl");
        let mut p = Project::memory();
        p.dir = Some(dir.to_path_buf());
        p.writable = write;
        let snap_seq = snap.as_ref().map_or(0, |s| s.seq);
        let file = match File::open(&path) {
            Ok(f) => Some(f),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(format!("cannot read log: {e}")),
        };
        if let Some(file) = file {
            let mut r = BufReader::new(file);
            let (mut line, mut n, mut offset) = (String::new(), 0usize, 0u64);
            loop {
                line.clear();
                let len = r.read_line(&mut line).map_err(|e| format!("cannot read log: {e}"))?;
                if len == 0 {
                    break;
                }
                n += 1;
                let start = offset;
                offset += len as u64;
                if line.trim().is_empty() {
                    p.log_len = offset;
                    continue;
                }
                let ev = match serde_json::from_str::<Event>(&line) {
                    Ok(ev) => ev,
                    // Only the last line may be torn; anything after it makes this corruption.
                    Err(_) if r.fill_buf().map_or(true, <[u8]>::is_empty) => break,
                    Err(e) => return Err(format!("events.jsonl line {n}: {e}")),
                };
                p.log_len = offset;
                p.index_next(start);
                if ev.seq > snap_seq {
                    p.replay_one(ev);
                    continue;
                }
                let at_snap = ev.seq == snap_seq;
                let (ts, same_cmd) = (ev.ts, snap.as_ref().is_some_and(|s| s.cmd == ev.cmd));
                p.track(ev);
                if let Some(s) = snap.take_if(|_| at_snap) {
                    if s.ts != ts || !same_cmd {
                        return Ok(None);
                    }
                    p.doc = Doc::from_snap(s.doc);
                    p.interval = s.interval;
                    p.checkpoints.push((snap_seq, p.doc.clone()));
                }
            }
            if write && p.log_len < offset {
                let f = OpenOptions::new().write(true).open(&path).map_err(|e| e.to_string())?;
                f.set_len(p.log_len).map_err(|e| e.to_string())?;
            }
        }
        if snap.is_some() {
            return Ok(None);
        }
        // A replay that passed a newer checkpoint than the snapshot on disk saves it for next time.
        if let Some((seq, doc)) = p.checkpoints.last().filter(|(seq, _)| write && *seq > snap_seq) {
            if let Some(ev) = p.range(seq - 1, *seq).first() {
                write_snapshot(dir, ev, p.interval, doc);
            }
        }
        Ok(Some(p))
    }

    /// Note where the next event starts in the log file, once every `INDEX_STRIDE` events.
    fn index_next(&mut self, offset: u64) {
        if self.total().is_multiple_of(INDEX_STRIDE) {
            self.index.push(offset);
        }
    }

    /// How many events the log holds, in memory or not.
    pub fn total(&self) -> u64 {
        self.base + self.events.len() as u64
    }

    /// Call `f` on events `after + 1 ..= upto`, reading those no longer in memory from the log file.
    fn visit(&self, after: u64, upto: u64, f: &mut dyn FnMut(&Event)) {
        let upto = upto.min(self.total());
        if after >= upto {
            return;
        }
        if after < self.base {
            self.visit_disk(after, upto.min(self.base), f);
        }
        let from = (after.max(self.base) - self.base) as usize;
        let to = (upto.saturating_sub(self.base) as usize).max(from);
        self.events[from..to].iter().for_each(f);
    }

    fn visit_disk(&self, after: u64, upto: u64, f: &mut dyn FnMut(&Event)) {
        let slot = (after / INDEX_STRIDE) as usize;
        let (Some(dir), Some(&offset)) = (&self.dir, self.index.get(slot)) else { return };
        let Ok(mut file) = File::open(dir.join("events.jsonl")) else { return };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return;
        }
        let mut r = BufReader::new(file);
        let (mut line, mut at) = (String::new(), slot as u64 * INDEX_STRIDE);
        while at < upto {
            line.clear();
            if r.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            if line.trim().is_empty() {
                continue;
            }
            if at >= after {
                let Ok(mut ev) = serde_json::from_str::<Event>(&line) else { return };
                ev.pixels = Vec::new();
                f(&ev);
            }
            at += 1;
        }
    }

    /// Events `after + 1 ..= upto` by position in the log (the same as `seq` in a log pxd wrote).
    pub fn range(&self, after: u64, upto: u64) -> Vec<Event> {
        let mut out = Vec::new();
        self.visit(after, upto, &mut |e| out.push(e.clone()));
        out
    }

    fn replay_one(&mut self, ev: Event) {
        let _ = script::exec(&mut self.doc, &ev.agent, &ev.cmd);
        self.finish(ev);
    }

    /// Bookkeeping for every event: agent list and memory window.
    fn track(&mut self, mut ev: Event) {
        if !self.agents.contains(&ev.agent) {
            self.agents.push(ev.agent.clone());
        }
        ev.pixels.truncate(MAX_PIXELS);
        self.events.push(ev);
        if let Some(old) = self.events.len().checked_sub(DETAIL_WINDOW + 1) {
            let e = &mut self.events[old];
            e.pixels = Vec::new();
            e.patch = None;
        }
        if self.dir.is_some() && self.events.len() >= EVENT_WINDOW + EVENT_WINDOW / 4 {
            let n = self.events.len() - EVENT_WINDOW;
            self.events.drain(..n);
            self.base += n as u64;
        }
    }

    /// Bookkeeping shared by live runs and replay. Returns true when this event made a checkpoint.
    fn finish(&mut self, ev: Event) -> bool {
        let seq = ev.seq;
        self.track(ev);
        if !seq.is_multiple_of(self.interval) {
            return false;
        }
        self.checkpoints.push((seq, self.doc.clone()));
        if self.checkpoints.len() > MAX_CHECKPOINTS {
            self.interval *= 2;
            let keep = self.interval;
            self.checkpoints.retain(|(s, _)| s % keep == 0);
        }
        true
    }

    /// Flush the log and snapshot the current canvas, so the next open replays nothing.
    pub fn save(&mut self) {
        self.sync_log();
        if let (true, Some(dir), Some(ev)) = (self.writable, &self.dir, self.events.last()) {
            write_snapshot(dir, ev, self.interval, &self.doc);
        }
    }

    /// Push the buffered log lines to the disk itself, so they survive a power loss.
    fn sync_log(&mut self) {
        if let Some(log) = &mut self.log {
            let _ = log.flush().and_then(|()| log.get_ref().sync_data());
        }
    }

    /// Run a script as `agent`. Stops at the first failing statement.
    pub fn run(&mut self, agent: &str, script: &str) -> Vec<Event> {
        let mut done = Vec::new();
        for stmt in statements(script) {
            let result = script::exec(&mut self.doc, agent, stmt);
            let ev = self.record(agent, stmt, result);
            let failed = !ev.ok;
            done.push(ev);
            if failed {
                break;
            }
        }
        self.sync_log();
        done
    }

    fn record(&mut self, agent: &str, stmt: &str, result: Result<Vec<Change>, String>) -> Event {
        let seq = self.events.last().map_or(1, |e| e.seq + 1);
        let pixel_cmd = stmt.split_whitespace().next().is_some_and(|c| PIXEL_COMMANDS.contains(&c));
        let mut ev = Event {
            seq,
            ts: now_ms(),
            agent: agent.into(),
            cmd: stmt.into(),
            ok: result.is_ok(),
            error: None,
            layer: self.doc.layers[self.doc.cur_layer].name.clone(),
            frame: self.doc.cur_frame,
            count: 0,
            bbox: None,
            pixels: Vec::new(),
            patch: None,
        };
        match result {
            Ok(changes) => {
                ev.count = changes.len();
                if let Some(first) = changes.first() {
                    let mut b = [first.x, first.y, first.x, first.y];
                    for c in &changes {
                        b = [b[0].min(c.x), b[1].min(c.y), b[2].max(c.x), b[3].max(c.y)];
                    }
                    ev.bbox = Some(b);
                    ev.layer = self.doc.layers[first.layer].name.clone();
                    ev.frame = first.frame;
                    ev.pixels = changes.iter().take(MAX_PIXELS).map(|c| [c.x, c.y]).collect();
                }
                if pixel_cmd {
                    let one_frame = changes.iter().all(|c| c.frame == ev.frame);
                    if changes.is_empty() {
                        ev.patch = Some(Vec::new());
                    } else if one_frame && changes.len() <= MAX_PIXELS {
                        let mut seen = HashSet::new();
                        let patch = changes
                            .iter()
                            .filter(|c| seen.insert((c.x, c.y)))
                            .map(|c| [c.x, c.y, self.doc.composite_at(ev.frame, c.x, c.y) as u32])
                            .collect();
                        ev.patch = Some(patch);
                    }
                }
            }
            Err(e) => {
                ev.error = Some(e);
                ev.patch = Some(Vec::new());
            }
        }
        self.write_log(&mut ev);
        if self.finish(ev.clone()) {
            if let Some(dir) = self.dir.clone() {
                // The snapshot must never be ahead of the log on disk.
                self.sync_log();
                write_snapshot(&dir, &ev, self.interval, &self.doc);
            }
        }
        ev
    }

    fn write_log(&mut self, ev: &mut Event) {
        let Some(dir) = self.dir.as_ref().filter(|_| self.writable) else { return };
        if self.log.is_none() {
            self.log =
                OpenOptions::new().create(true).append(true).open(dir.join("events.jsonl")).ok().map(BufWriter::new);
        }
        let Some(log) = &mut self.log else { return };
        // Big edits keep their bbox and count on disk, not every pixel.
        let pixels = if ev.pixels.len() > PERSIST_PIXELS { std::mem::take(&mut ev.pixels) } else { Vec::new() };
        if let Ok(line) = serde_json::to_string(&*ev) {
            if writeln!(log, "{line}").is_ok() {
                if (self.base + self.events.len() as u64).is_multiple_of(INDEX_STRIDE) {
                    self.index.push(self.log_len);
                }
                self.log_len += line.len() as u64 + 1;
            }
        }
        if !pixels.is_empty() {
            ev.pixels = pixels;
        }
    }

    /// The canvas as it was after event `seq` (time travel): the nearest checkpoint plus a short replay.
    pub fn doc_at(&self, seq: u64) -> Doc {
        let (mut doc, from) = match self.checkpoints.iter().rev().find(|(s, _)| *s <= seq) {
            Some((s, d)) => (d.clone(), *s),
            None => (Doc::new(32, 32), 0),
        };
        self.visit(from, seq, &mut |e| {
            let _ = script::exec(&mut doc, &e.agent, &e.cmd);
        });
        doc
    }

    pub fn agents(&self) -> &[String] {
        &self.agents
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("pxd-test-{tag}-{}-{}", std::process::id(), now_ms()))
    }

    #[test]
    fn statements_split_and_skip_comments() {
        let s = statements("canvas 8 8; color r #ff0000\n// note\n\n px 0 0 r");
        assert_eq!(s, vec!["canvas 8 8", "color r #ff0000", "px 0 0 r"]);
    }

    #[test]
    fn run_stops_at_first_error_and_logs_it() {
        let mut p = Project::memory();
        let evs = p.run("a", "canvas 8 8\npx 99 0 x\npx 0 0 x");
        assert_eq!(evs.len(), 2);
        assert!(evs[0].ok && !evs[1].ok);
        assert!(evs[1].error.is_some());
        assert_eq!(evs[1].patch, Some(Vec::new()), "a failed command changes nothing");
    }

    #[test]
    fn event_reports_bbox_and_layer() {
        let mut p = Project::memory();
        let evs = p.run("a", "canvas 8 8\ncolor r #ff0000\nrect 2 3 3 2 r fill");
        let e = evs.last().unwrap();
        assert_eq!(e.count, 6);
        assert_eq!(e.bbox, Some([2, 3, 4, 4]));
        assert_eq!(e.layer, "base");
    }

    #[test]
    fn time_travel_replays_prefix() {
        let mut p = Project::memory();
        p.run("a", "canvas 8 8\ncolor r #ff0000\npx 1 1 r\npx 2 2 r");
        assert_eq!(p.doc_at(3).get(2, 2), 0);
        assert_eq!(p.doc_at(4).get(2, 2), 1);
    }

    #[test]
    fn open_replays_the_log_from_disk() {
        let dir = tmp("open");
        {
            let mut p = Project::open(&dir).unwrap();
            p.run("a", "canvas 8 8\ncolor r #ff0000\npx 4 4 r");
        }
        let p = Project::open(&dir).unwrap();
        assert_eq!(p.events.len(), 3);
        assert_eq!(p.doc.get(4, 4), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn torn_last_line_is_dropped_and_trimmed() {
        let dir = tmp("torn");
        {
            let mut p = Project::open(&dir).unwrap();
            p.run("a", "canvas 8 8\ncolor r #ff0000\npx 4 4 r");
        }
        let log = dir.join("events.jsonl");
        let mut f = OpenOptions::new().append(true).open(&log).unwrap();
        write!(f, "{{\"seq\":4,\"ts\":1,\"agent\":\"a\",\"cmd\":\"px 5 5").unwrap();
        drop(f);
        let read = Project::open_read(&dir).unwrap();
        assert_eq!(read.events.len(), 3);
        assert!(fs::read_to_string(&log).unwrap().ends_with("px 5 5"), "a read-only open leaves the torn line");
        let mut p = Project::open(&dir).unwrap();
        assert_eq!(p.events.len(), 3);
        p.run("a", "px 6 6 r");
        drop(p);
        let p = Project::open(&dir).unwrap();
        assert_eq!(p.events.len(), 4, "the new event is appended cleanly after the trim");
        assert_eq!(p.doc.get(6, 6), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn old_events_leave_memory_and_are_read_back_from_the_log() {
        let dir = tmp("paged");
        let n = EVENT_WINDOW * 2;
        let mut script = String::from("canvas 16 16\ncolor r #ff0000\ncolor b #0000ff\n");
        for i in 0..n {
            script.push_str(&format!("px {} {} {}\n", i % 16, (i / 16) % 16, if i % 3 == 0 { "r" } else { "b" }));
        }
        let mut p = Project::open(&dir).unwrap();
        p.run("a", &script);
        let check = |p: &Project| {
            assert_eq!(p.total(), n as u64 + 3);
            assert!(p.events.len() <= EVENT_WINDOW + EVENT_WINDOW / 4, "memory holds a window, not the log");
            let page = p.range(3, 5);
            assert_eq!(page.iter().map(|e| e.cmd.as_str()).collect::<Vec<_>>(), ["px 0 0 r", "px 1 0 b"]);
            let seqs: Vec<u64> = p.range(p.base - 2, p.base + 2).iter().map(|e| e.seq).collect();
            assert_eq!(seqs, (p.base - 1..=p.base + 2).collect::<Vec<_>>(), "a page spans disk and memory");
            assert_eq!(p.range(INDEX_STRIDE * 3, INDEX_STRIDE * 3 + 1)[0].seq, INDEX_STRIDE * 3 + 1);
            let early = p.doc_at(5);
            assert_eq!((early.get(0, 0), early.get(1, 0), early.get(2, 0)), (1, 2, 0), "time travel reads from disk");
        };
        check(&p);
        let live = p.doc.composite(0);
        drop(p);
        let mut p = Project::open(&dir).unwrap();
        check(&p);
        assert_eq!(p.doc.composite(0), live);
        p.run("a", "px 0 0 clear");
        assert_eq!(p.range(p.total() - 1, p.total())[0].seq, n as u64 + 4);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_second_writer_is_refused_while_readers_still_open() {
        let dir = tmp("lock");
        let mut p = Project::open(&dir).unwrap();
        p.run("a", "canvas 8 8\ncolor r #ff0000\npx 4 4 r");
        assert!(Project::open(&dir).err().unwrap().contains("open in another pxd process"));
        let mut read = Project::open_read(&dir).unwrap();
        assert_eq!(read.doc.get(4, 4), 1);
        read.run("a", "px 5 5 r");
        drop((p, read));
        let p = Project::open(&dir).unwrap();
        assert_eq!(p.events.len(), 3, "a read-only project writes nothing");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn open_resumes_from_the_snapshot_and_matches_a_full_replay() {
        let dir = tmp("snap");
        let mut script =
            String::from("canvas 16 16\ncolor r #ff0000\ncolor b #0000ff\nlayer add top\ncopy s 0 0 2 2\n");
        for i in 0..2300 {
            script.push_str(&format!("px {} {} {}\n", i % 16, (i / 16) % 16, if i % 3 == 0 { "r" } else { "b" }));
        }
        script.push_str("layer add under\nlayer move under bottom\npaste s 4 4\n");
        {
            let mut p = Project::open(&dir).unwrap();
            p.run("a", &script);
        }
        let snap = read_snapshot(&dir).expect("a live checkpoint writes the snapshot");
        assert_eq!(snap.seq, 2000);
        let full = {
            let mut d = Doc::new(32, 32);
            for stmt in statements(&script) {
                let _ = script::exec(&mut d, "a", stmt);
            }
            d
        };
        let mut p = Project::open(&dir).unwrap();
        assert_eq!(p.events.len(), statements(&script).len());
        assert_eq!(p.doc.composite(0), full.composite(0));
        assert_eq!(p.doc.undo_changes, full.undo_changes);
        assert_eq!(p.doc.stamps, full.stamps);
        p.run("a", "undo 3\npx 0 0 r");
        let mut f = full;
        script::exec(&mut f, "a", "undo 3").unwrap();
        script::exec(&mut f, "a", "px 0 0 r").unwrap();
        assert_eq!(p.doc.composite(0), f.composite(0), "undo and cursors behave the same after a resume");
        let early = {
            let mut d = Doc::new(32, 32);
            for stmt in statements(&script).into_iter().take(10) {
                let _ = script::exec(&mut d, "a", stmt);
            }
            d
        };
        assert_eq!(p.doc_at(10).composite(0), early.composite(0), "time travel before the snapshot still works");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_snapshot_that_does_not_match_the_log_is_ignored() {
        let dir = tmp("snapbad");
        let mut script = String::from("canvas 8 8\ncolor r #ff0000\n");
        for _ in 0..1100 {
            script.push_str("px 1 1 r\n");
        }
        {
            let mut p = Project::open(&dir).unwrap();
            p.run("a", &script);
        }
        let log = fs::read_to_string(dir.join("events.jsonl")).unwrap();
        fs::write(dir.join("events.jsonl"), log.replace("px 1 1 r", "px 2 2 r")).unwrap();
        let p = Project::open(&dir).unwrap();
        assert_eq!(p.doc.get(1, 1), 0, "the stale snapshot was not used");
        assert_eq!(p.doc.get(2, 2), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn corrupt_middle_line_is_an_error() {
        let dir = tmp("corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("events.jsonl"),
            "not json\n{\"seq\":2,\"ts\":1,\"agent\":\"a\",\"cmd\":\"canvas 4 4\",\"ok\":true}\n",
        )
        .unwrap();
        assert!(Project::open(&dir).err().unwrap().contains("line 1"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn patch_applied_to_the_previous_frame_gives_the_new_frame() {
        let mut p = Project::memory();
        p.run("a", "canvas 16 16\ncolor r #ff0000\ncolor b #0000ff\nlayer add top\nrect 2 2 8 8 r fill");
        let mut shown = p.doc.composite(0);
        let script = "ellipse 8 8 5 5 b fill\nlayer use base\nrect 0 0 4 4 b fill\nlayer use top\noutline r\nmirror x\nshift 1 1\nundo\nlayer hide base\nclear 0 0 3 3\nreplace b r";
        for stmt in statements(script) {
            let ev = p.run("a", stmt).remove(0);
            match &ev.patch {
                Some(patch) => {
                    for [x, y, v] in patch {
                        shown[(y * 16 + x) as usize] = *v as u8;
                    }
                }
                None => shown = p.doc.composite(p.doc.cur_frame),
            }
            assert_eq!(shown, p.doc.composite(ev.frame), "after: {stmt}");
        }
    }

    #[test]
    fn structural_commands_have_no_patch() {
        let mut p = Project::memory();
        let evs = p.run("a", "canvas 4 4\ncolor r #ff0000\nlayer add x\nframe add");
        assert!(evs.iter().all(|e| e.patch.is_none()));
    }

    #[test]
    fn checkpoints_give_the_same_canvas_as_a_full_replay() {
        let mut p = Project::memory();
        let mut script = String::from("canvas 32 32\ncolor r #ff0000\ncolor b #0000ff\n");
        for i in 0..3500 {
            match i % 7 {
                6 => script.push_str("undo\n"),
                _ => script.push_str(&format!(
                    "px {} {} {}\n",
                    i % 32,
                    (i / 32) % 32,
                    if i % 2 == 0 { "r" } else { "b" }
                )),
            }
        }
        p.run("a", &script);
        assert!(!p.checkpoints.is_empty());
        for seq in [1, 999, 1000, 1001, 2500, 3000, 3502] {
            let fast = p.doc_at(seq);
            let slow = {
                let mut d = Doc::new(32, 32);
                for e in p.events.iter().take_while(|e| e.seq <= seq) {
                    let _ = script::exec(&mut d, &e.agent, &e.cmd);
                }
                d
            };
            assert_eq!(fast.composite(0), slow.composite(0), "seq {seq}");
            assert_eq!(fast.undo_changes, slow.undo_changes, "undo state at {seq}");
        }
    }

    #[test]
    fn checkpoints_thin_out_instead_of_growing() {
        let mut p = Project::memory();
        p.run("a", "canvas 4 4\ncolor r #ff0000");
        let mut script = String::new();
        for _ in 0..(MAX_CHECKPOINTS as u64 * CHECKPOINT_START + 5000) {
            script.push_str("px 0 0 r\n");
        }
        p.run("a", &script);
        assert!(p.checkpoints.len() <= MAX_CHECKPOINTS);
        assert!(p.interval > CHECKPOINT_START);
        assert_eq!(p.doc_at(70_000).get(0, 0), 1);
    }

    #[test]
    fn old_events_drop_pixel_detail_and_big_edits_persist_without_it() {
        let dir = tmp("detail");
        let mut p = Project::open(&dir).unwrap();
        p.run("a", "canvas 64 64\ncolor r #ff0000\nrect 0 0 64 64 r fill");
        let big = p.events.last().unwrap();
        assert_eq!(big.count, 4096);
        assert_eq!(big.pixels.len(), 4096, "kept in memory for the live viewer");
        let on_disk = fs::read_to_string(dir.join("events.jsonl")).unwrap();
        assert!(on_disk.lines().last().unwrap().len() < 300, "disk line has the bbox but no pixel list");
        let mut script = String::new();
        for _ in 0..DETAIL_WINDOW + 10 {
            script.push_str("px 1 1 r\npx 1 1 clear\n");
        }
        p.run("a", &script);
        assert!(p.events[2].pixels.is_empty() && p.events[2].patch.is_none());
        assert!(!p.events.last().unwrap().pixels.is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
