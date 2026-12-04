//! Random scripts: replay must rebuild the same document, and no statement may panic or hang.

use pixel_draw::doc::Doc;
use pixel_draw::{script, Project};
use serde_json::{to_value, Value};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[(self.next() % of.len() as u64) as usize]
    }

    /// Mostly on a 16x16 canvas, sometimes just outside it.
    fn n(&mut self) -> i64 {
        (self.next() % 22) as i64 - 3
    }
}

const COLORS: [&str; 8] = ["r", "b", "k", "clear", "#00ff00", "1", "9", "nope"];
const LAYERS: [&str; 4] = ["base", "one", "two", "open"];

fn statement(r: &mut Rng) -> String {
    let (c, c2, l) = (r.pick(&COLORS), r.pick(&COLORS), r.pick(&LAYERS));
    let (x, y, w, h) = (r.n(), r.n(), r.n(), r.n());
    match r.next() % 40 {
        0 => format!("color {} #{:06x}", r.pick(&["r", "b", "k"]), r.next() % 0x1000000),
        1 => format!("layer add {l} {}", r.pick(&["", "shared"])),
        2 | 3 => format!("layer use {l}"),
        4 => format!("layer {} {l}", r.pick(&["show", "hide"])),
        5 => format!("layer move {l} {}", r.pick(&["up", "down", "top", "bottom", "below base", "above one"])),
        6 => format!("frame {}", r.pick(&["add", "dup", "use 0", "use 1", "use 7"])),
        7 => format!("tag walk 0 {}", r.next() % 3),
        8 | 9 => format!("line {x} {y} {w} {h} {c}"),
        10 | 11 => format!("rect {x} {y} {w} {h} {c} {}", r.pick(&["", "fill"])),
        12 | 13 => format!("ellipse {x} {y} {w} {h} {c} {}", r.pick(&["", "fill"])),
        14 => format!("fill {x} {y} {c}"),
        15 => format!("replace {c} {c2}"),
        16 => format!("outline {c} {}", r.pick(&["", "mode=inner", "diag=true", "scope=all"])),
        17 => format!("mirror {} {}", r.pick(&["x", "y"]), r.pick(&["", "from=right", "from=bottom", "rect=2,2,8,6"])),
        18 => format!("dither {x} {y} {w} {h} {c} {c2} pattern={}", r.pick(&["checker", "hlines", "bayer", "zig"])),
        19 => format!(
            "gradient {x} {y} {w} {h} ramp=r,b,k dir={} {}",
            r.pick(&["down", "left", "diag"]),
            r.pick(&["", "mask=opaque"])
        ),
        20 => format!("shift {} {} {}", r.n() - 8, r.n() - 8, r.pick(&["", "wrap=true"])),
        21 => format!("clear {}", r.pick(&["", "2 2 5 5"])),
        22 | 23 => format!("undo {}", r.pick(&["", "2", "5"])),
        24 => format!("copy s {x} {y} {w} {h} {}", r.pick(&["", "scope=all"])),
        25 | 26 => format!("paste s {x} {y} {}", r.pick(&["", "flip=x", "flip=xy", "mode=replace"])),
        28 => format!("lock {x} {y} {w} {h}"),
        29 => "unlock".to_string(),
        27 if r.next().is_multiple_of(8) => format!("canvas {} {}", 8 + r.next() % 12, 8 + r.next() % 12),
        _ => format!("px {x} {y} {c}"),
    }
}

fn state(doc: &Doc) -> Value {
    to_value(doc.to_snap()).unwrap()
}

#[test]
fn reopen_read_only_open_and_time_travel_match_the_live_document() {
    for seed in 1..=4u64 {
        let dir = std::env::temp_dir().join(format!("pxd-prop-{}-{seed}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut r = Rng(seed * 0x9e37_79b9_7f4a_7c15);
        let mut p = Project::open(&dir).unwrap();
        p.run("a", "canvas 16 16\ncolor r #ff0000\ncolor b #0000ff\ncolor k #000000\nlayer add open shared");
        let mut marks: Vec<(u64, Value)> = Vec::new();
        while p.total() < 1300 {
            let batch: Vec<String> = (0..20).map(|_| statement(&mut r)).collect();
            p.run(r.pick(&["a", "b"]), &batch.join("\n"));
            if r.next().is_multiple_of(8) {
                marks.push((p.total(), state(&p.doc)));
            }
        }
        let (live, total) = (state(&p.doc), p.total());
        for (seq, then) in &marks {
            assert_eq!(&state(&p.doc_at(*seq)), then, "seed {seed}: time travel to {seq}");
        }
        assert_eq!(state(&Project::open_read(&dir).unwrap().doc), live, "seed {seed}: read-only open");
        drop(p);
        let p = Project::open(&dir).unwrap();
        assert_eq!(p.total(), total);
        assert_eq!(state(&p.doc), live, "seed {seed}: reopen");
        let mut fresh = Project::memory();
        for e in p.range(0, total) {
            fresh.run(&e.agent, &e.cmd);
        }
        assert_eq!(state(&fresh.doc), live, "seed {seed}: the log alone rebuilds the document");
        for (seq, then) in &marks {
            assert_eq!(&state(&p.doc_at(*seq)), then, "seed {seed}: time travel to {seq} after a reopen");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

const SOUP: [&str; 40] = [
    "canvas",
    "color",
    "palette",
    "layer",
    "frame",
    "tag",
    "px",
    "line",
    "rect",
    "ellipse",
    "fill",
    "replace",
    "outline",
    "mirror",
    "copy",
    "paste",
    "dither",
    "gradient",
    "shift",
    "clear",
    "undo",
    "add",
    "use",
    "move",
    "x",
    "r",
    "#ff00ff",
    "#ggg",
    "0",
    "3",
    "-1",
    "15",
    "16",
    "32768",
    "-32769",
    "2147483647",
    "1e9",
    "é",
    "rect=1,2,3",
    "ramp=r,r",
];

#[test]
fn no_statement_panics_and_a_failed_one_draws_nothing() {
    let mut r = Rng(0x5eed);
    let mut doc = Doc::new(16, 16);
    for i in 0..30_000 {
        if i % 500 == 0 {
            doc = Doc::new(16, 16);
            script::exec(&mut doc, "a", "color r #ff0000").unwrap();
        }
        let stmt = if r.next().is_multiple_of(2) {
            statement(&mut r)
        } else {
            (0..1 + r.next() % 7).map(|_| r.pick(&SOUP)).collect::<Vec<_>>().join(" ")
        };
        let before: Vec<Vec<Vec<u8>>> = doc.layers.iter().map(|l| l.cels.clone()).collect();
        let reset = stmt.starts_with("canvas");
        if script::exec(&mut doc, r.pick(&["a", "b"]), &stmt).is_err() && !reset {
            let after: Vec<Vec<Vec<u8>>> = doc.layers.iter().map(|l| l.cels.clone()).collect();
            assert!(before == after, "failed statement drew pixels: {stmt}");
        }
    }
}
