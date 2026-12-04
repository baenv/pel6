//! The command language. One statement per line (or separated by `;`).
//! Lines starting with `//` are comments. Colors are names, `#hex` or palette indices.

use crate::doc::{Change, Doc, Layer, Lock, Stamp, Tag};
use std::collections::HashMap;

/// Numbers in a statement stay in this range, far past any canvas, so coordinate math cannot overflow.
const MAX_NUMBER: i32 = 1 << 15;
const MAX_LOCKS: usize = 64;

/// The part of `0..len` that lands on the canvas when drawn from `start`: a huge size costs nothing.
fn on_canvas(start: i32, len: i32, side: u32) -> std::ops::Range<i32> {
    (-start).max(0)..len.min(side as i32 - start)
}

const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

const PICO8: [(&str, &str); 16] = [
    ("black", "#000000"),
    ("navy", "#1d2b53"),
    ("plum", "#7e2553"),
    ("green", "#008751"),
    ("brown", "#ab5236"),
    ("dark_gray", "#5f574f"),
    ("light_gray", "#c2c3c7"),
    ("white", "#fff1e8"),
    ("red", "#ff004d"),
    ("orange", "#ffa300"),
    ("yellow", "#ffec27"),
    ("lime", "#00e436"),
    ("blue", "#29adff"),
    ("lavender", "#83769c"),
    ("pink", "#ff77a8"),
    ("peach", "#ffccaa"),
];
const GAMEBOY: [(&str, &str); 4] = [("gb0", "#0f380f"), ("gb1", "#306230"), ("gb2", "#8bac0f"), ("gb3", "#9bbc0f")];

pub const HELP: &str = "\
canvas W H                      new canvas (resets everything)
color NAME #hex                 define or recolor a named color
palette pico8|gameboy           load a preset palette
layer add NAME [shared]         new layer, owned by the agent unless shared
layer use|show|hide NAME
layer move NAME up|down|top|bottom|below OTHER|above OTHER   change the drawing order
frame add|dup|use [N]
tag NAME FROM TO                name a frame range
px X Y C
line X0 Y0 X1 Y1 C
rect X Y W H C [fill]
ellipse CX CY RX RY C [fill]
fill X Y C                      flood fill (4-connected) on the current layer
replace FROM TO                 swap one color for another on the current layer
outline C [mode=outer|inner] [diag=true] [scope=all]   scope=all outlines the flattened layers
mirror x|y [from=left|right|top|bottom] [rect=X,Y,W,H]   rect limits it to a region
copy NAME X Y W H [scope=all]   save a region of the current layer (or all layers) as a stamp
paste NAME X Y [flip=x|y|xy] [mode=over|replace]   draw a stamp; over skips transparent pixels
dither X Y W H C1 C2 [pattern=checker|hlines|vlines|bayer] [level=0..16]
gradient X Y W H ramp=a,b,c [dir=down|up|left|right|diag] [mask=opaque]
shift DX DY [wrap=true]
clear [X Y W H]
undo [N]
lock X Y W H                    only you may change this region of the current layer, on every frame
unlock                          release your locks on the current layer";

/// Run one statement. Returns the pixel changes it made.
pub fn exec(doc: &mut Doc, agent: &str, stmt: &str) -> Result<Vec<Change>, String> {
    doc.enter(agent);
    let result = exec_inner(doc, agent, stmt);
    doc.leave(agent);
    result
}

/// A drawing command: it changes pixels of the current layer and reports each change.
type Stroke = fn(&mut Doc, &Args, &mut Vec<Change>) -> Result<(), String>;

fn exec_inner(doc: &mut Doc, agent: &str, stmt: &str) -> Result<Vec<Change>, String> {
    let toks: Vec<&str> = stmt.split_whitespace().collect();
    let Some((&cmd, rest)) = toks.split_first() else {
        return Ok(Vec::new());
    };
    let a = Args::new(rest);
    let stroke: Stroke = match cmd {
        "canvas" => return canvas_cmd(doc, &a).map(|_| Vec::new()),
        "color" => return color_cmd(doc, &a).map(|_| Vec::new()),
        "palette" => return palette_cmd(doc, &a).map(|_| Vec::new()),
        "layer" => return layer_cmd(doc, agent, &a).map(|_| Vec::new()),
        "frame" => return frame_cmd(doc, &a).map(|_| Vec::new()),
        "tag" => return tag_cmd(doc, &a).map(|_| Vec::new()),
        "copy" => return copy_cmd(doc, &a).map(|_| Vec::new()),
        "lock" => return lock_cmd(doc, agent, &a).map(|_| Vec::new()),
        "unlock" => return unlock_cmd(doc, agent).map(|_| Vec::new()),
        "undo" => {
            let n = if a.pos.is_empty() { 1 } else { a.int(0, "N")?.max(1) as usize };
            return doc.apply_undo(n, agent);
        }
        "px" => draw_px,
        "line" => draw_line,
        "rect" => draw_rect,
        "ellipse" => draw_ellipse,
        "fill" => draw_fill,
        "replace" => draw_replace,
        "outline" => draw_outline,
        "mirror" => draw_mirror,
        "dither" => draw_dither,
        "gradient" => draw_gradient,
        "shift" => draw_shift,
        "paste" => draw_paste,
        "clear" => draw_clear,
        other => return Err(format!("unknown command '{other}' (try: pxd help)")),
    };
    check_owner(doc, agent)?;
    let mut out = Vec::new();
    stroke(doc, &a, &mut out)?;
    // A stroke that reached into another agent's locked region is taken back whole.
    if let Some(l) = out.iter().find_map(|c| doc.locked(agent, c.layer, c.x, c.y)) {
        let (who, at) = (l.owner.clone(), format!("{},{} {}x{}", l.x, l.y, l.w, l.h));
        for c in out.iter().rev() {
            doc.layers[c.layer].cels[c.frame][(c.y * doc.w + c.x) as usize] = c.old;
        }
        return Err(format!("region {at} of this layer is locked by '{who}'; draw outside it or ask them to unlock"));
    }
    if !out.is_empty() {
        doc.push_undo(out.clone());
    }
    Ok(out)
}

fn canvas_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(2, "canvas W H")?;
    let (w, h) = (a.int(0, "W")?, a.int(1, "H")?);
    let ok = |v: i32| (1..=Doc::MAX_SIDE as i32).contains(&v);
    if !ok(w) || !ok(h) {
        return Err(format!("canvas size must be 1..={}", Doc::MAX_SIDE));
    }
    *doc = Doc::new(w as u32, h as u32);
    Ok(())
}

fn color_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(2, "color NAME #hex")?;
    doc.def_color(a.pos[0], a.pos[1])?;
    Ok(())
}

fn palette_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(1, "palette pico8|gameboy")?;
    let set: &[(&str, &str)] = match a.pos[0] {
        "pico8" => &PICO8,
        "gameboy" => &GAMEBOY,
        p => return Err(format!("unknown palette '{p}' (pico8, gameboy)")),
    };
    for (n, h) in set {
        doc.def_color(n, h)?;
    }
    Ok(())
}

fn tag_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(3, "tag NAME FROM TO")?;
    let (from, to) = (a.int(1, "FROM")?, a.int(2, "TO")?);
    if from < 0 || to < from || to as usize >= doc.frames {
        return Err(format!("tag range must be within 0..{}", doc.frames));
    }
    doc.tags.retain(|t| t.name != a.pos[0]);
    doc.tags.push(Tag { name: a.pos[0].into(), from: from as usize, to: to as usize });
    Ok(())
}

fn copy_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(5, "copy NAME X Y W H [scope=all]")?;
    let (x, y, w, h) = region(doc, a, 1)?;
    let all = match a.kw.get("scope").copied().unwrap_or("layer") {
        "layer" => false,
        "all" => true,
        m => return Err(format!("copy scope '{m}' must be layer or all")),
    };
    let src = if all { doc.composite(doc.cur_frame) } else { doc.cel().clone() };
    let cw = doc.w as usize;
    let px = (y..y + h).flat_map(|py| src[py * cw + x..py * cw + x + w].to_vec()).collect();
    doc.stamps.insert(a.pos[0].into(), Stamp { w: w as u32, h: h as u32, px });
    Ok(())
}

fn lock_cmd(doc: &mut Doc, agent: &str, a: &Args) -> Result<(), String> {
    a.need(4, "lock X Y W H")?;
    check_owner(doc, agent)?;
    let (x, y, w, h) = region(doc, a, 0)?;
    let (x, y, w, h, layer) = (x as u32, y as u32, w as u32, h as u32, doc.cur_layer);
    let taken = doc
        .locks
        .iter()
        .find(|l| l.owner != agent && l.layer == layer && x < l.x + l.w && l.x < x + w && y < l.y + l.h && l.y < y + h);
    if let Some(l) = taken {
        return Err(format!("the region overlaps one locked by '{}' ({},{} {}x{})", l.owner, l.x, l.y, l.w, l.h));
    }
    if doc.locks.len() >= MAX_LOCKS {
        return Err(format!("at most {MAX_LOCKS} regions can be locked; unlock one first"));
    }
    doc.locks.push(Lock { owner: agent.into(), layer, x, y, w, h });
    Ok(())
}

fn unlock_cmd(doc: &mut Doc, agent: &str) -> Result<(), String> {
    let (layer, held) = (doc.cur_layer, doc.locks.len());
    doc.locks.retain(|l| l.owner != agent || l.layer != layer);
    if doc.locks.len() == held {
        return Err(format!("you hold no lock on layer '{}'", doc.layers[layer].name));
    }
    Ok(())
}

fn draw_px(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(3, "px X Y C")?;
    let (x, y) = (a.int(0, "X")?, a.int(1, "Y")?);
    if !doc.in_bounds(x, y) {
        return Err(format!("({x},{y}) is outside the {}x{} canvas", doc.w, doc.h));
    }
    let c = doc.color(a.pos[2])?;
    doc.put(x, y, c, out);
    Ok(())
}

fn draw_line(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(5, "line X0 Y0 X1 Y1 C")?;
    let c = doc.color(a.pos[4])?;
    line(doc, (a.int(0, "X0")?, a.int(1, "Y0")?), (a.int(2, "X1")?, a.int(3, "Y1")?), c, out);
    Ok(())
}

fn draw_rect(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(5, "rect X Y W H C [fill]")?;
    let (x, y, w, h) = (a.int(0, "X")?, a.int(1, "Y")?, a.int(2, "W")?, a.int(3, "H")?);
    let c = doc.color(a.pos[4])?;
    let fill = a.pos.get(5) == Some(&"fill") || a.flag("fill");
    for j in on_canvas(y, h, doc.h) {
        for i in on_canvas(x, w, doc.w) {
            if fill || i == 0 || j == 0 || i == w - 1 || j == h - 1 {
                doc.put(x + i, y + j, c, out);
            }
        }
    }
    Ok(())
}

fn draw_ellipse(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(5, "ellipse CX CY RX RY C [fill]")?;
    let (cx, cy, rx, ry) = (a.int(0, "CX")?, a.int(1, "CY")?, a.int(2, "RX")?, a.int(3, "RY")?);
    if rx < 1 || ry < 1 {
        return Err("ellipse radii must be at least 1".into());
    }
    let c = doc.color(a.pos[4])?;
    let fill = a.pos.get(5) == Some(&"fill") || a.flag("fill");
    let inside = |x: i32, y: i32| {
        let (dx, dy) = ((x - cx) as f64, (y - cy) as f64);
        dx * dx / (rx * rx) as f64 + dy * dy / (ry * ry) as f64 <= 1.0 + 0.5 / rx.max(ry) as f64
    };
    for y in (cy - ry - 1).max(0)..=(cy + ry + 1).min(doc.h as i32 - 1) {
        for x in (cx - rx - 1).max(0)..=(cx + rx + 1).min(doc.w as i32 - 1) {
            if inside(x, y)
                && (fill || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| !inside(x + dx, y + dy)))
            {
                doc.put(x, y, c, out);
            }
        }
    }
    Ok(())
}

fn draw_fill(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(3, "fill X Y C")?;
    let (x, y) = (a.int(0, "X")?, a.int(1, "Y")?);
    if !doc.in_bounds(x, y) {
        return Err(format!("({x},{y}) is outside the canvas"));
    }
    let c = doc.color(a.pos[2])?;
    let target = doc.get(x, y);
    if target != c {
        let mut stack = vec![(x, y)];
        while let Some((px, py)) = stack.pop() {
            if !doc.in_bounds(px, py) || doc.get(px, py) != target {
                continue;
            }
            doc.put(px, py, c, out);
            stack.extend([(px + 1, py), (px - 1, py), (px, py + 1), (px, py - 1)]);
        }
    }
    Ok(())
}

fn draw_replace(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(2, "replace FROM TO")?;
    let (from, to) = (doc.color(a.pos[0])?, doc.color(a.pos[1])?);
    let mut new = doc.cel().clone();
    new.iter_mut().filter(|p| **p == from).for_each(|p| *p = to);
    doc.commit(&new, out);
    Ok(())
}

fn draw_outline(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(1, "outline C [mode=outer|inner] [diag=true] [scope=all]")?;
    let c = doc.color(a.pos[0])?;
    let inner = match a.kw.get("mode").copied().unwrap_or("outer") {
        "outer" => false,
        "inner" => true,
        m => return Err(format!("outline mode '{m}' must be outer or inner")),
    };
    let all = match a.kw.get("scope").copied().unwrap_or("layer") {
        "layer" => false,
        "all" => true,
        m => return Err(format!("outline scope '{m}' must be layer or all")),
    };
    if all && inner {
        return Err("outline scope=all only supports mode=outer".into());
    }
    let diag = a.flag("diag");
    // `scope=all` reads the flattened visible layers and draws on the current layer.
    let src = if all { doc.composite(doc.cur_frame) } else { doc.cel().clone() };
    let mut new = doc.cel().clone();
    let (w, h) = (doc.w as i32, doc.h as i32);
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 0 } else { src[(y * w + x) as usize] };
    let n4 = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let n8 = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    for y in 0..h {
        for x in 0..w {
            let here = at(x, y);
            let hit = if inner {
                here != 0 && n4.iter().any(|&(dx, dy)| at(x + dx, y + dy) == 0)
            } else {
                let ns: &[(i32, i32)] = if diag { &n8 } else { &n4 };
                here == 0 && ns.iter().any(|&(dx, dy)| at(x + dx, y + dy) != 0)
            };
            if hit {
                new[(y * w + x) as usize] = c;
            }
        }
    }
    doc.commit(&new, out);
    Ok(())
}

fn draw_mirror(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(1, "mirror x|y [from=left|right|top|bottom] [rect=X,Y,W,H]")?;
    let cur = doc.cel().clone();
    let mut new = cur.clone();
    let w = doc.w as usize;
    let (rx, ry, rw, rh) = match a.kw.get("rect") {
        None => (0, 0, w, doc.h as usize),
        Some(spec) => {
            let nums: Vec<&str> = spec.split(',').collect();
            if nums.len() != 4 {
                return Err(format!("mirror rect '{spec}' must be X,Y,W,H"));
            }
            region(doc, &Args::new(&nums), 0)?
        }
    };
    match a.pos[0] {
        "x" => {
            let from_right = a.kw.get("from").copied() == Some("right");
            for y in ry..ry + rh {
                for i in 0..rw / 2 {
                    let (l, r) = (rx + i, rx + rw - 1 - i);
                    let (src, dst) = if from_right { (r, l) } else { (l, r) };
                    new[y * w + dst] = cur[y * w + src];
                }
            }
        }
        "y" => {
            let from_bottom = a.kw.get("from").copied() == Some("bottom");
            for j in 0..rh / 2 {
                let (t, b) = (ry + j, ry + rh - 1 - j);
                let (src, dst) = if from_bottom { (b, t) } else { (t, b) };
                new[dst * w + rx..dst * w + rx + rw].copy_from_slice(&cur[src * w + rx..src * w + rx + rw]);
            }
        }
        ax => return Err(format!("mirror axis '{ax}' must be x or y")),
    }
    doc.commit(&new, out);
    Ok(())
}

fn draw_dither(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(6, "dither X Y W H C1 C2 [pattern=...]")?;
    let (x, y, w, h) = (a.int(0, "X")?, a.int(1, "Y")?, a.int(2, "W")?, a.int(3, "H")?);
    let (c1, c2) = (doc.color(a.pos[4])?, doc.color(a.pos[5])?);
    let pattern = a.kw.get("pattern").copied().unwrap_or("checker");
    let level: u32 = a.kw.get("level").and_then(|v| v.parse().ok()).unwrap_or(8).min(16);
    for j in on_canvas(y, h, doc.h) {
        for i in on_canvas(x, w, doc.w) {
            let (px, py) = (x + i, y + j);
            let second = match pattern {
                "checker" => (px + py).rem_euclid(2) == 1,
                "hlines" => py.rem_euclid(2) == 1,
                "vlines" => px.rem_euclid(2) == 1,
                "bayer" => BAYER[py.rem_euclid(4) as usize][px.rem_euclid(4) as usize] < level,
                p => return Err(format!("unknown dither pattern '{p}'")),
            };
            doc.put(px, py, if second { c2 } else { c1 }, out);
        }
    }
    Ok(())
}

fn draw_gradient(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(4, "gradient X Y W H ramp=a,b,c")?;
    let (x, y, w, h) = (a.int(0, "X")?, a.int(1, "Y")?, a.int(2, "W")?, a.int(3, "H")?);
    let ramp_spec = a.kw.get("ramp").ok_or("gradient needs ramp=a,b,c")?;
    let mut ramp = Vec::new();
    for s in ramp_spec.split(',') {
        ramp.push(doc.color(s)?);
    }
    if ramp.len() < 2 {
        return Err("gradient ramp needs at least 2 colors".into());
    }
    let dir = a.kw.get("dir").copied().unwrap_or("down");
    let masked = a.kw.get("mask").copied() == Some("opaque");
    let span = |n: i32| (n - 1).max(1) as f64;
    for j in on_canvas(y, h, doc.h) {
        for i in on_canvas(x, w, doc.w) {
            let t = match dir {
                "down" => j as f64 / span(h),
                "up" => 1.0 - j as f64 / span(h),
                "right" => i as f64 / span(w),
                "left" => 1.0 - i as f64 / span(w),
                "diag" => (i + j) as f64 / (span(w) + span(h)),
                d => return Err(format!("unknown gradient dir '{d}'")),
            };
            let pos = t * (ramp.len() - 1) as f64;
            let lo = (pos.floor() as usize).min(ramp.len() - 2);
            let frac = pos - lo as f64;
            let (px, py) = (x + i, y + j);
            let thr = BAYER[py.rem_euclid(4) as usize][px.rem_euclid(4) as usize] as f64;
            let pick = if frac * 16.0 > thr { lo + 1 } else { lo };
            if !masked || doc.get(px, py) != 0 {
                doc.put(px, py, ramp[pick], out);
            }
        }
    }
    Ok(())
}

fn draw_shift(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(2, "shift DX DY [wrap=true]")?;
    let (dx, dy) = (a.int(0, "DX")?, a.int(1, "DY")?);
    let wrap = a.flag("wrap");
    let cur = doc.cel().clone();
    let mut new = vec![0u8; cur.len()];
    let (w, h) = (doc.w as i32, doc.h as i32);
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = (x + dx, y + dy);
            let (nx, ny) = if wrap { (nx.rem_euclid(w), ny.rem_euclid(h)) } else { (nx, ny) };
            if nx >= 0 && ny >= 0 && nx < w && ny < h {
                new[(ny * w + nx) as usize] = cur[(y * w + x) as usize];
            }
        }
    }
    doc.commit(&new, out);
    Ok(())
}

fn draw_paste(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    a.need(3, "paste NAME X Y [flip=x|y|xy] [mode=over|replace]")?;
    let s = doc
        .stamps
        .get(a.pos[0])
        .cloned()
        .ok_or_else(|| format!("no stamp named '{}' (make one with: copy NAME X Y W H)", a.pos[0]))?;
    let (x, y) = (a.int(1, "X")?, a.int(2, "Y")?);
    let (fx, fy) = match a.kw.get("flip").copied().unwrap_or("none") {
        "none" => (false, false),
        "x" => (true, false),
        "y" => (false, true),
        "xy" => (true, true),
        f => return Err(format!("paste flip '{f}' must be x, y or xy")),
    };
    let replace = match a.kw.get("mode").copied().unwrap_or("over") {
        "over" => false,
        "replace" => true,
        m => return Err(format!("paste mode '{m}' must be over or replace")),
    };
    for j in 0..s.h {
        for i in 0..s.w {
            let sx = if fx { s.w - 1 - i } else { i };
            let sy = if fy { s.h - 1 - j } else { j };
            let c = s.px[(sy * s.w + sx) as usize];
            if c != 0 || replace {
                doc.put(x + i as i32, y + j as i32, c, out);
            }
        }
    }
    Ok(())
}

fn draw_clear(doc: &mut Doc, a: &Args, out: &mut Vec<Change>) -> Result<(), String> {
    if a.pos.is_empty() {
        let zeros = vec![0u8; doc.cel().len()];
        doc.commit(&zeros, out);
    } else {
        a.need(4, "clear [X Y W H]")?;
        let (x, y, w, h) = (a.int(0, "X")?, a.int(1, "Y")?, a.int(2, "W")?, a.int(3, "H")?);
        for j in on_canvas(y, h, doc.h) {
            for i in on_canvas(x, w, doc.w) {
                doc.put(x + i, y + j, 0, out);
            }
        }
    }
    Ok(())
}

/// Read `X Y W H` from positional args starting at `at`; the region must lie inside the canvas.
fn region(doc: &Doc, a: &Args, at: usize) -> Result<(usize, usize, usize, usize), String> {
    let (x, y, w, h) = (a.int(at, "X")?, a.int(at + 1, "Y")?, a.int(at + 2, "W")?, a.int(at + 3, "H")?);
    if w < 1 || h < 1 {
        return Err("region width and height must be at least 1".into());
    }
    if !doc.in_bounds(x, y) || !doc.in_bounds(x + w - 1, y + h - 1) {
        return Err(format!("region {x},{y} {w}x{h} is outside the {}x{} canvas", doc.w, doc.h));
    }
    Ok((x as usize, y as usize, w as usize, h as usize))
}

fn check_owner(doc: &Doc, agent: &str) -> Result<(), String> {
    let l = &doc.layers[doc.cur_layer];
    match &l.owner {
        Some(o) if o != agent => Err(format!(
            "layer '{}' is owned by '{o}'; add your own layer (layer add NAME) or ask for a shared one",
            l.name
        )),
        _ => Ok(()),
    }
}

fn layer_cmd(doc: &mut Doc, agent: &str, a: &Args) -> Result<(), String> {
    a.need(2, "layer add|use|show|hide|move NAME")?;
    let name = a.pos[1];
    match a.pos[0] {
        "add" => {
            if doc.layer_index(name).is_some() {
                return Err(format!("layer '{name}' already exists"));
            }
            let shared = a.pos.get(2) == Some(&"shared") || a.flag("shared");
            doc.layers.push(Layer {
                name: name.into(),
                owner: if shared { None } else { Some(agent.into()) },
                visible: true,
                cels: vec![vec![0; (doc.w * doc.h) as usize]; doc.frames],
            });
            doc.cur_layer = doc.layers.len() - 1;
        }
        sub @ ("use" | "show" | "hide") => {
            let i = doc.layer_index(name).ok_or_else(|| format!("no layer named '{name}'"))?;
            match sub {
                "use" => doc.cur_layer = i,
                "show" => doc.layers[i].visible = true,
                _ => doc.layers[i].visible = false,
            }
        }
        "move" => {
            let usage = "layer move NAME up|down|top|bottom|below OTHER|above OTHER";
            a.need(3, usage)?;
            let i = doc.layer_index(name).ok_or_else(|| format!("no layer named '{name}'"))?;
            if let Some(o) = &doc.layers[i].owner {
                if o != agent {
                    return Err(format!("layer '{name}' is owned by '{o}'; only its owner can move it"));
                }
            }
            let last = doc.layers.len() - 1;
            let to = match a.pos[2] {
                "up" => (i + 1).min(last),
                "down" => i.saturating_sub(1),
                "top" => last,
                "bottom" => 0,
                rel @ ("below" | "above") => {
                    let other = *a.pos.get(3).ok_or_else(|| format!("usage: {usage}"))?;
                    let j = doc.layer_index(other).ok_or_else(|| format!("no layer named '{other}'"))?;
                    if j == i {
                        return Err("a layer cannot move relative to itself".into());
                    }
                    // Position of `other` once `name` is taken out of the stack.
                    let j = if j > i { j - 1 } else { j };
                    if rel == "below" {
                        j
                    } else {
                        j + 1
                    }
                }
                w => return Err(format!("unknown layer move '{w}' (up, down, top, bottom, below, above)")),
            };
            doc.move_layer(i, to);
        }
        s => return Err(format!("unknown layer command '{s}'")),
    }
    Ok(())
}

fn frame_cmd(doc: &mut Doc, a: &Args) -> Result<(), String> {
    a.need(1, "frame add|dup|use [N]")?;
    match a.pos[0] {
        "add" => {
            let n = (doc.w * doc.h) as usize;
            doc.layers.iter_mut().for_each(|l| l.cels.push(vec![0; n]));
            doc.frames += 1;
            doc.cur_frame = doc.frames - 1;
        }
        "dup" => {
            let f = doc.cur_frame;
            doc.layers.iter_mut().for_each(|l| {
                let copy = l.cels[f].clone();
                l.cels.push(copy);
            });
            doc.frames += 1;
            doc.cur_frame = doc.frames - 1;
        }
        "use" => {
            let n = a.int(1, "N")?;
            if n < 0 || n as usize >= doc.frames {
                return Err(format!("frame {n} does not exist ({} frames)", doc.frames));
            }
            doc.cur_frame = n as usize;
        }
        s => return Err(format!("unknown frame command '{s}'")),
    }
    Ok(())
}

fn line(doc: &mut Doc, (x0, y0): (i32, i32), (x1, y1): (i32, i32), c: u8, out: &mut Vec<Change>) {
    let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
    let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (x0, y0, dx + dy);
    loop {
        doc.put(x, y, c, out);
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

struct Args<'a> {
    pos: Vec<&'a str>,
    kw: HashMap<&'a str, &'a str>,
}

impl<'a> Args<'a> {
    fn new(toks: &[&'a str]) -> Self {
        let mut a = Args { pos: Vec::new(), kw: HashMap::new() };
        for t in toks {
            match t.split_once('=') {
                Some((k, v)) if !k.is_empty() => {
                    a.kw.insert(k, v);
                }
                _ => a.pos.push(t),
            }
        }
        a
    }

    fn need(&self, n: usize, usage: &str) -> Result<(), String> {
        if self.pos.len() < n {
            Err(format!("usage: {usage}"))
        } else {
            Ok(())
        }
    }

    fn int(&self, i: usize, name: &str) -> Result<i32, String> {
        let s = self.pos.get(i).ok_or_else(|| format!("missing {name}"))?;
        let v: i32 = s.parse().map_err(|_| format!("{name} must be an integer, got '{s}'"))?;
        if v.abs() > MAX_NUMBER {
            return Err(format!("{name} must be within -{MAX_NUMBER}..={MAX_NUMBER}, got {s}"));
        }
        Ok(v)
    }

    fn flag(&self, k: &str) -> bool {
        matches!(self.kw.get(k).copied(), Some("true") | Some("1") | Some("yes"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Doc, s: &str) -> Result<Vec<Change>, String> {
        exec(d, "a", s)
    }

    fn ready() -> Doc {
        let mut d = Doc::new(8, 8);
        run(&mut d, "color r #ff0000").unwrap();
        run(&mut d, "color k #000000").unwrap();
        d
    }

    #[test]
    fn rect_filled_and_outline() {
        let mut d = ready();
        run(&mut d, "rect 1 1 4 4 r").unwrap();
        assert_eq!(d.get(1, 1), 1);
        assert_eq!(d.get(2, 2), 0);
        run(&mut d, "rect 1 1 4 4 r fill").unwrap();
        assert_eq!(d.get(2, 2), 1);
    }

    #[test]
    fn huge_sizes_are_clipped_and_huge_numbers_refused() {
        let mut d = ready();
        assert_eq!(run(&mut d, "rect -30000 -30000 32768 32768 r fill").unwrap().len(), 64);
        assert_eq!(run(&mut d, "clear 0 0 32768 32768").unwrap().len(), 64);
        assert_eq!(run(&mut d, "ellipse 4 4 30000 30000 r fill").unwrap().len(), 64);
        assert!(run(&mut d, "rect 0 0 2147483647 1 r").unwrap_err().contains("within -32768..=32768"));
    }

    #[test]
    fn a_locked_region_refuses_other_agents_and_takes_their_stroke_back() {
        let mut d = ready();
        exec(&mut d, "alice", "lock 0 0 4 4").unwrap();
        exec(&mut d, "alice", "px 1 1 r").unwrap();
        let err = exec(&mut d, "bob", "rect 2 2 4 4 k fill").unwrap_err();
        assert!(err.contains("region 0,0 4x4") && err.contains("locked by 'alice'"), "{err}");
        assert_eq!(d.get(5, 5), 0, "the part outside the lock is taken back too");
        exec(&mut d, "bob", "rect 4 4 4 4 k fill").unwrap();
        assert!(exec(&mut d, "bob", "lock 3 3 2 2").unwrap_err().contains("overlaps"));
        assert!(exec(&mut d, "bob", "undo 2").unwrap_err().contains("locked by 'alice'"));
        assert_eq!((d.get(1, 1), d.get(5, 5)), (1, 2), "a refused undo changes nothing");
        assert!(exec(&mut d, "bob", "unlock").unwrap_err().contains("no lock"));
        exec(&mut d, "alice", "unlock").unwrap();
        exec(&mut d, "bob", "px 1 1 k").unwrap();
    }

    #[test]
    fn a_lock_follows_its_layer_when_the_layer_moves() {
        let mut d = ready();
        exec(&mut d, "alice", "layer add top shared").unwrap();
        exec(&mut d, "alice", "lock 0 0 2 2").unwrap();
        exec(&mut d, "alice", "layer move top bottom").unwrap();
        exec(&mut d, "bob", "layer use top").unwrap();
        assert!(exec(&mut d, "bob", "px 0 0 r").is_err());
        exec(&mut d, "bob", "layer use base").unwrap();
        exec(&mut d, "bob", "px 0 0 r").unwrap();
    }

    #[test]
    fn flood_fill_respects_walls() {
        let mut d = ready();
        run(&mut d, "rect 0 0 8 8 k").unwrap();
        run(&mut d, "fill 3 3 r").unwrap();
        assert_eq!(d.get(3, 3), 1);
        assert_eq!(d.get(0, 0), 2);
    }

    #[test]
    fn outline_outer_wraps_shape() {
        let mut d = ready();
        run(&mut d, "px 3 3 r").unwrap();
        run(&mut d, "outline k").unwrap();
        assert_eq!(d.get(2, 3), 2);
        assert_eq!(d.get(3, 2), 2);
        assert_eq!(d.get(2, 2), 0);
        run(&mut d, "outline k diag=true").unwrap();
    }

    #[test]
    fn outline_scope_all_wraps_every_layer() {
        let mut d = ready();
        run(&mut d, "px 3 3 r").unwrap();
        run(&mut d, "layer add top").unwrap();
        run(&mut d, "px 4 3 r").unwrap();
        run(&mut d, "layer add line").unwrap();
        run(&mut d, "outline k scope=all").unwrap();
        assert_eq!(d.get(2, 3), 2);
        assert_eq!(d.get(5, 3), 2);
        assert_eq!(d.get(3, 3), 0, "interior of the other layers stays untouched");
        assert!(run(&mut d, "outline k scope=all mode=inner").is_err());
        assert!(run(&mut d, "outline k scope=nope").is_err());
    }

    #[test]
    fn mirror_copies_left_half() {
        let mut d = ready();
        run(&mut d, "px 1 2 r").unwrap();
        run(&mut d, "mirror x").unwrap();
        assert_eq!(d.get(6, 2), 1);
    }

    #[test]
    fn undo_reverts_last_group() {
        let mut d = ready();
        run(&mut d, "rect 0 0 3 3 r fill").unwrap();
        run(&mut d, "px 5 5 k").unwrap();
        run(&mut d, "undo").unwrap();
        assert_eq!(d.get(5, 5), 0);
        assert_eq!(d.get(1, 1), 1);
        run(&mut d, "undo").unwrap();
        assert_eq!(d.get(1, 1), 0);
    }

    #[test]
    fn owner_blocks_other_agents() {
        let mut d = ready();
        exec(&mut d, "alice", "layer add art").unwrap();
        exec(&mut d, "bob", "layer use art").unwrap();
        assert!(exec(&mut d, "bob", "px 0 0 r").unwrap_err().contains("owned by 'alice'"));
        assert!(exec(&mut d, "alice", "px 0 0 r").is_ok());
        assert!(exec(&mut d, "bob", "undo").is_err());
    }

    #[test]
    fn each_agent_has_its_own_layer_and_frame_cursor() {
        let mut d = ready();
        exec(&mut d, "alice", "layer add a").unwrap();
        exec(&mut d, "bob", "layer add b").unwrap();
        // alice's cursor is still on her layer even though bob added one since.
        exec(&mut d, "alice", "px 1 1 r").unwrap();
        exec(&mut d, "bob", "px 2 2 r").unwrap();
        let (a, b) = (d.layer_index("a").unwrap(), d.layer_index("b").unwrap());
        assert_eq!(d.layers[a].cels[0][(8 + 1) as usize], 1);
        assert_eq!(d.layers[b].cels[0][(2 * 8 + 2) as usize], 1);
        // a newcomer starts on the shared base layer
        exec(&mut d, "carol", "px 3 3 r").unwrap();
        assert_eq!(d.layers[0].cels[0][(3 * 8 + 3) as usize], 1);
        // frames are per agent too
        exec(&mut d, "alice", "frame add").unwrap();
        exec(&mut d, "bob", "px 4 4 r").unwrap();
        assert_eq!(d.layers[b].cels[0][(4 * 8 + 4) as usize], 1, "bob is still on frame 0");
    }

    #[test]
    fn ellipse_and_line_draw_pixels() {
        let mut d = ready();
        run(&mut d, "ellipse 4 4 3 2 r fill").unwrap();
        assert_eq!(d.get(4, 4), 1);
        run(&mut d, "line 0 0 7 7 k").unwrap();
        assert_eq!(d.get(7, 7), 2);
    }

    #[test]
    fn gradient_fills_ramp_ends() {
        let mut d = ready();
        run(&mut d, "gradient 0 0 8 8 ramp=r,k dir=down").unwrap();
        assert_eq!(d.get(0, 0), 1);
        assert_eq!(d.get(0, 7), 2);
    }

    #[test]
    fn errors_are_readable() {
        let mut d = ready();
        assert!(run(&mut d, "px 99 0 r").unwrap_err().contains("outside"));
        assert!(run(&mut d, "px a b r").unwrap_err().contains("integer"));
        assert!(run(&mut d, "bogus").unwrap_err().contains("unknown command"));
        assert!(run(&mut d, "px 0 0 nocolor").unwrap_err().contains("unknown color"));
    }

    #[test]
    fn layer_move_changes_order_and_keeps_cursors_and_undo() {
        let mut d = ready();
        exec(&mut d, "alice", "layer add front").unwrap();
        exec(&mut d, "alice", "px 1 1 r").unwrap();
        exec(&mut d, "bob", "layer add back").unwrap();
        exec(&mut d, "bob", "px 1 1 k").unwrap();
        assert_eq!(d.composite(0)[9], 2, "bob's layer is on top");
        exec(&mut d, "bob", "layer move back below front").unwrap();
        assert_eq!(d.layers.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["base", "back", "front"]);
        assert_eq!(d.composite(0)[9], 1, "alice's layer is on top now");
        // cursors follow their layers
        exec(&mut d, "alice", "px 2 2 r").unwrap();
        assert_eq!(d.layers[2].cels[0][2 * 8 + 2], 1);
        // undo history follows its layer: carol draws, moves a new layer under it, then undoes
        exec(&mut d, "carol", "layer add c1").unwrap();
        exec(&mut d, "carol", "px 3 3 r").unwrap();
        exec(&mut d, "carol", "layer add c2").unwrap();
        exec(&mut d, "carol", "layer move c2 bottom").unwrap();
        let c1 = d.layer_index("c1").unwrap();
        assert_eq!(d.layers[c1].cels[0][3 * 8 + 3], 1);
        exec(&mut d, "carol", "undo").unwrap();
        assert_eq!(d.layers[c1].cels[0][3 * 8 + 3], 0, "undo reverted the pixel on c1 at its new index");
        assert_eq!(d.layers[d.layer_index("back").unwrap()].cels[0][9], 2, "bob's pixel is untouched");
        assert!(exec(&mut d, "alice", "layer move back top").unwrap_err().contains("owned by 'bob'"));
        exec(&mut d, "alice", "layer move front bottom").unwrap();
        assert_eq!(d.layers[0].name, "front");
        exec(&mut d, "alice", "layer move front up").unwrap();
        assert_eq!(d.layers[1].name, "front");
        exec(&mut d, "alice", "layer move front above back").unwrap();
        assert_eq!(d.layer_index("front").unwrap(), d.layer_index("back").unwrap() + 1);
        assert!(run(&mut d, "layer move front sideways").is_err());
    }

    #[test]
    fn copy_and_paste_with_flip_and_modes() {
        let mut d = ready();
        run(&mut d, "px 0 0 r").unwrap();
        run(&mut d, "px 1 0 k").unwrap();
        run(&mut d, "copy dot 0 0 2 1").unwrap();
        run(&mut d, "paste dot 4 4").unwrap();
        assert_eq!((d.get(4, 4), d.get(5, 4)), (1, 2));
        run(&mut d, "paste dot 4 5 flip=x").unwrap();
        assert_eq!((d.get(4, 5), d.get(5, 5)), (2, 1));
        // over skips transparent pixels, replace writes them
        run(&mut d, "copy gap 2 0 2 1").unwrap();
        run(&mut d, "paste gap 4 4").unwrap();
        assert_eq!(d.get(4, 4), 1);
        run(&mut d, "paste gap 4 4 mode=replace").unwrap();
        assert_eq!(d.get(4, 4), 0);
        // copy scope=all reads the flattened layers
        run(&mut d, "layer add top").unwrap();
        run(&mut d, "copy all 0 0 2 1 scope=all").unwrap();
        run(&mut d, "paste all 0 7").unwrap();
        assert_eq!((d.get(0, 7), d.get(1, 7)), (1, 2));
        assert!(run(&mut d, "paste nope 0 0").unwrap_err().contains("no stamp"));
        assert!(run(&mut d, "copy big 6 6 4 4").unwrap_err().contains("outside"));
    }

    #[test]
    fn paste_respects_layer_owner() {
        let mut d = ready();
        exec(&mut d, "alice", "px 0 0 r").unwrap();
        exec(&mut d, "alice", "copy s 0 0 1 1").unwrap();
        exec(&mut d, "alice", "layer add mine").unwrap();
        exec(&mut d, "bob", "layer use mine").unwrap();
        assert!(exec(&mut d, "bob", "paste s 3 3").unwrap_err().contains("owned by 'alice'"));
    }

    #[test]
    fn mirror_rect_only_touches_the_region() {
        let mut d = ready();
        run(&mut d, "px 0 0 r").unwrap();
        run(&mut d, "px 4 1 k").unwrap();
        run(&mut d, "mirror x rect=4,0,4,4").unwrap();
        assert_eq!(d.get(7, 1), 2, "mirrored inside the region");
        assert_eq!(d.get(7, 0), 0, "the pixel outside the region is not mirrored");
        assert_eq!(d.get(0, 0), 1);
        run(&mut d, "mirror y rect=4,0,4,4").unwrap();
        assert_eq!(d.get(4, 2), 2);
        assert!(run(&mut d, "mirror x rect=6,0,4,4").unwrap_err().contains("outside"));
        assert!(run(&mut d, "mirror x rect=1,2").is_err());
    }

    #[test]
    fn frames_and_tags() {
        let mut d = ready();
        run(&mut d, "px 0 0 r").unwrap();
        run(&mut d, "frame dup").unwrap();
        assert_eq!(d.frames, 2);
        assert_eq!(d.get(0, 0), 1);
        run(&mut d, "tag walk 0 1").unwrap();
        assert!(run(&mut d, "tag bad 0 5").is_err());
    }
}
