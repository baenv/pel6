use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

pub type Rgba = [u8; 4];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    /// Agent that may draw on this layer; `None` means shared.
    pub owner: Option<String>,
    pub visible: bool,
    /// One palette-index buffer per frame.
    pub cels: Vec<Vec<u8>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    pub from: usize,
    pub to: usize,
}

/// A saved region of palette indices (`copy`), drawn again with `paste`. 0 is transparent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stamp {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

/// A region of one layer, on every frame, that only `owner` may change (`lock`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lock {
    pub owner: String,
    pub layer: usize,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// Everything a `Doc` holds, in a form that can be written to disk and read back.
#[derive(Serialize, Deserialize)]
pub struct DocSnap {
    w: u32,
    h: u32,
    palette: Vec<Rgba>,
    names: HashMap<String, u8>,
    layers: Vec<Layer>,
    frames: usize,
    tags: Vec<Tag>,
    cursors: HashMap<String, (usize, usize)>,
    /// Each change as `[layer, frame, x, y, old, new]`.
    undo: Vec<Vec<[u32; 6]>>,
    stamps: HashMap<String, Stamp>,
    #[serde(default)]
    locks: Vec<Lock>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub layer: usize,
    pub frame: usize,
    pub x: u32,
    pub y: u32,
    pub old: u8,
    pub new: u8,
}

#[derive(Clone, Debug)]
pub struct Doc {
    pub w: u32,
    pub h: u32,
    /// Index 0 is always transparent.
    pub palette: Vec<Rgba>,
    pub names: HashMap<String, u8>,
    pub layers: Vec<Layer>,
    pub frames: usize,
    pub tags: Vec<Tag>,
    /// The layer and frame the running command draws on. Each agent has its own (see `enter`).
    pub cur_layer: usize,
    pub cur_frame: usize,
    cursors: HashMap<String, (usize, usize)>,
    pub undo: Vec<Arc<Vec<Change>>>,
    /// Total changes held by `undo`, kept under `MAX_UNDO_CHANGES`.
    pub undo_changes: usize,
    pub stamps: HashMap<String, Stamp>,
    pub locks: Vec<Lock>,
}

impl Doc {
    pub const MAX_SIDE: u32 = 512;
    /// Undo memory is bounded so a long session of big fills cannot grow without limit.
    /// Both limits are pure functions of the command sequence, so replay stays deterministic.
    pub const MAX_UNDO_GROUPS: usize = 200;
    pub const MAX_UNDO_CHANGES: usize = 1_000_000;

    pub fn new(w: u32, h: u32) -> Doc {
        Doc {
            w,
            h,
            palette: vec![[0, 0, 0, 0]],
            names: HashMap::new(),
            layers: vec![Layer {
                name: "base".into(),
                owner: None,
                visible: true,
                cels: vec![vec![0; (w * h) as usize]],
            }],
            frames: 1,
            tags: Vec::new(),
            cur_layer: 0,
            cur_frame: 0,
            cursors: HashMap::new(),
            undo: Vec::new(),
            undo_changes: 0,
            stamps: HashMap::new(),
            locks: Vec::new(),
        }
    }

    pub fn to_snap(&self) -> DocSnap {
        DocSnap {
            w: self.w,
            h: self.h,
            palette: self.palette.clone(),
            names: self.names.clone(),
            layers: self.layers.clone(),
            frames: self.frames,
            tags: self.tags.clone(),
            cursors: self.cursors.clone(),
            undo: self
                .undo
                .iter()
                .map(|g| {
                    g.iter().map(|c| [c.layer as u32, c.frame as u32, c.x, c.y, c.old as u32, c.new as u32]).collect()
                })
                .collect(),
            stamps: self.stamps.clone(),
            locks: self.locks.clone(),
        }
    }

    pub fn from_snap(s: DocSnap) -> Doc {
        let undo: Vec<Arc<Vec<Change>>> = s
            .undo
            .into_iter()
            .map(|g| {
                Arc::new(
                    g.into_iter()
                        .map(|[layer, frame, x, y, old, new]| Change {
                            layer: layer as usize,
                            frame: frame as usize,
                            x,
                            y,
                            old: old as u8,
                            new: new as u8,
                        })
                        .collect(),
                )
            })
            .collect();
        Doc {
            w: s.w,
            h: s.h,
            palette: s.palette,
            names: s.names,
            layers: s.layers,
            frames: s.frames,
            tags: s.tags,
            cur_layer: 0,
            cur_frame: 0,
            cursors: s.cursors,
            undo_changes: undo.iter().map(|g| g.len()).sum(),
            undo,
            stamps: s.stamps,
            locks: s.locks,
        }
    }

    /// Move layer `from` to position `to` (0 is the bottom). Cursors and undo history follow the layer.
    pub fn move_layer(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let n = self.layers.len();
        let mut order: Vec<usize> = (0..n).collect();
        let moved = order.remove(from);
        order.insert(to, moved);
        let mut map = vec![0; n];
        for (new, &old) in order.iter().enumerate() {
            map[old] = new;
        }
        let layer = self.layers.remove(from);
        self.layers.insert(to, layer);
        self.cur_layer = map[self.cur_layer.min(n - 1)];
        for c in self.cursors.values_mut() {
            c.0 = map[c.0.min(n - 1)];
        }
        self.locks.iter_mut().for_each(|l| l.layer = map[l.layer]);
        for g in &mut self.undo {
            if g.iter().any(|c| map[c.layer] != c.layer) {
                Arc::make_mut(g).iter_mut().for_each(|c| c.layer = map[c.layer]);
            }
        }
    }

    /// The lock that stops `agent` changing pixel (x, y) of `layer`, if there is one.
    pub fn locked(&self, agent: &str, layer: usize, x: u32, y: u32) -> Option<&Lock> {
        self.locks
            .iter()
            .find(|l| l.owner != agent && l.layer == layer && x >= l.x && x < l.x + l.w && y >= l.y && y < l.y + l.h)
    }

    /// Switch to `agent`'s own layer and frame cursor, so agents cannot move each other's.
    pub fn enter(&mut self, agent: &str) {
        let (l, f) = self.cursors.get(agent).copied().unwrap_or((0, 0));
        self.cur_layer = l.min(self.layers.len() - 1);
        self.cur_frame = f.min(self.frames - 1);
    }

    /// Remember where `agent` left its cursor.
    pub fn leave(&mut self, agent: &str) {
        self.cursors.insert(agent.to_string(), (self.cur_layer, self.cur_frame));
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.w && (y as u32) < self.h
    }

    fn at(&self, x: i32, y: i32) -> usize {
        y as usize * self.w as usize + x as usize
    }

    /// The pixel buffer of the current layer and frame.
    pub fn cel(&self) -> &Vec<u8> {
        &self.layers[self.cur_layer].cels[self.cur_frame]
    }

    /// Current-layer pixel; out of bounds reads as transparent.
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if self.in_bounds(x, y) {
            self.cel()[self.at(x, y)]
        } else {
            0
        }
    }

    /// Write one pixel on the current layer, clipped to the canvas.
    pub fn put(&mut self, x: i32, y: i32, c: u8, out: &mut Vec<Change>) {
        if !self.in_bounds(x, y) {
            return;
        }
        let i = self.at(x, y);
        let (layer, frame) = (self.cur_layer, self.cur_frame);
        let old = self.layers[layer].cels[frame][i];
        if old != c {
            self.layers[layer].cels[frame][i] = c;
            out.push(Change { layer, frame, x: x as u32, y: y as u32, old, new: c });
        }
    }

    /// Replace the whole current cel, recording only the pixels that differ.
    pub fn commit(&mut self, new: &[u8], out: &mut Vec<Change>) {
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let c = new[self.at(x, y)];
                self.put(x, y, c, out);
            }
        }
    }

    pub fn parse_hex(s: &str) -> Result<Rgba, String> {
        let h = s.strip_prefix('#').ok_or_else(|| format!("'{s}' is not a #hex color"))?;
        if (h.len() != 6 && h.len() != 8) || !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("'{s}' must be #rrggbb or #rrggbbaa"));
        }
        let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
        Ok([b(0), b(2), b(4), if h.len() == 8 { b(6) } else { 255 }])
    }

    pub fn add_color(&mut self, rgba: Rgba) -> Result<u8, String> {
        if rgba[3] == 0 {
            return Ok(0);
        }
        if let Some(i) = self.palette.iter().skip(1).position(|c| *c == rgba) {
            return Ok((i + 1) as u8);
        }
        if self.palette.len() >= 256 {
            return Err("palette is full (255 colors)".into());
        }
        self.palette.push(rgba);
        Ok((self.palette.len() - 1) as u8)
    }

    /// Define or redefine a named color. Redefining recolors every pixel that uses it.
    pub fn def_color(&mut self, name: &str, hex: &str) -> Result<u8, String> {
        let valid = !name.is_empty()
            && !name.starts_with('#')
            && name.parse::<u32>().is_err()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !valid {
            return Err(format!("bad color name '{name}': use letters, digits, _ or -, not a number"));
        }
        let rgba = Doc::parse_hex(hex)?;
        if rgba[3] == 0 {
            return Err("a named color cannot be fully transparent".into());
        }
        let key = name.to_ascii_lowercase();
        if let Some(&i) = self.names.get(&key) {
            self.palette[i as usize] = rgba;
            return Ok(i);
        }
        let i = self.add_color(rgba)?;
        self.names.insert(key, i);
        Ok(i)
    }

    /// Resolve a color spec: palette index, `#hex`, a name, or `clear`.
    pub fn color(&mut self, spec: &str) -> Result<u8, String> {
        let low = spec.to_ascii_lowercase();
        if matches!(low.as_str(), "clear" | "none" | "transparent") {
            return Ok(0);
        }
        if spec.starts_with('#') {
            let rgba = Doc::parse_hex(spec)?;
            return self.add_color(rgba);
        }
        if let Ok(n) = spec.parse::<usize>() {
            return if n < self.palette.len() {
                Ok(n as u8)
            } else {
                Err(format!("palette index {n} does not exist ({} colors)", self.palette.len()))
            };
        }
        self.names.get(&low).copied().ok_or_else(|| format!("unknown color '{spec}' (define it with: color NAME #hex)"))
    }

    pub fn layer_index(&self, name: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.name == name)
    }

    /// Visible layers flattened to palette indices, top layer wins.
    pub fn composite(&self, frame: usize) -> Vec<u8> {
        let mut out = vec![0u8; (self.w * self.h) as usize];
        for l in self.layers.iter().filter(|l| l.visible) {
            if let Some(cel) = l.cels.get(frame) {
                for (o, &p) in out.iter_mut().zip(cel) {
                    if p != 0 {
                        *o = p;
                    }
                }
            }
        }
        out
    }

    /// The flattened value of one pixel, without building the whole composite.
    pub fn composite_at(&self, frame: usize, x: u32, y: u32) -> u8 {
        let i = (y * self.w + x) as usize;
        self.layers
            .iter()
            .rev()
            .filter(|l| l.visible)
            .find_map(|l| l.cels.get(frame).map(|c| c[i]).filter(|&p| p != 0))
            .unwrap_or(0)
    }

    /// Record a change group for undo, dropping the oldest groups past the limits.
    pub fn push_undo(&mut self, group: Vec<Change>) {
        self.undo_changes += group.len();
        self.undo.push(Arc::new(group));
        while self.undo.len() > Self::MAX_UNDO_GROUPS || self.undo_changes > Self::MAX_UNDO_CHANGES {
            let dropped = self.undo.remove(0);
            self.undo_changes -= dropped.len();
        }
    }

    pub fn rgba(&self, idx: &[u8]) -> Vec<u8> {
        idx.iter().flat_map(|&i| self.palette[i as usize]).collect()
    }

    /// Revert up to `n` change groups. Fails if one touches a layer owned by another agent.
    pub fn apply_undo(&mut self, n: usize, agent: &str) -> Result<Vec<Change>, String> {
        // Check every group first, so a refused undo reverts nothing.
        for c in self.undo.iter().rev().take(n).flat_map(|g| g.iter()) {
            if let Some(o) = self.layers[c.layer].owner.as_ref().filter(|o| *o != agent) {
                return Err(format!("cannot undo: layer '{}' is owned by '{o}'", self.layers[c.layer].name));
            }
            if let Some(l) = self.locked(agent, c.layer, c.x, c.y) {
                return Err(format!("cannot undo: it would change a region locked by '{}'", l.owner));
            }
        }
        let mut out = Vec::new();
        for _ in 0..n {
            let Some(group) = self.undo.pop() else { break };
            self.undo_changes -= group.len();
            for c in group.iter().rev() {
                self.layers[c.layer].cels[c.frame][(c.y * self.w + c.x) as usize] = c.old;
                out.push(Change { layer: c.layer, frame: c.frame, x: c.x, y: c.y, old: c.new, new: c.old });
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_resolve_and_dedupe() {
        let mut d = Doc::new(4, 4);
        let a = d.def_color("Skin", "#f0b18e").unwrap();
        assert_eq!(d.color("skin").unwrap(), a);
        assert_eq!(d.color("#f0b18e").unwrap(), a);
        assert_eq!(d.color("clear").unwrap(), 0);
        assert!(d.color("nope").is_err());
        assert!(d.color("9").is_err());
        assert!(d.def_color("12", "#000000").is_err());
    }

    #[test]
    fn redefine_recolors() {
        let mut d = Doc::new(2, 2);
        let a = d.def_color("c", "#ff0000").unwrap();
        d.def_color("c", "#00ff00").unwrap();
        assert_eq!(d.palette[a as usize], [0, 255, 0, 255]);
    }

    #[test]
    fn undo_memory_is_bounded() {
        let mut d = Doc::new(2, 2);
        let c = Change { layer: 0, frame: 0, x: 0, y: 0, old: 0, new: 1 };
        for _ in 0..Doc::MAX_UNDO_GROUPS + 50 {
            d.push_undo(vec![c.clone()]);
        }
        assert_eq!(d.undo.len(), Doc::MAX_UNDO_GROUPS);
        assert_eq!(d.undo_changes, Doc::MAX_UNDO_GROUPS);
        d.push_undo(vec![c; Doc::MAX_UNDO_CHANGES + 1]);
        assert!(d.undo.is_empty() && d.undo_changes == 0, "one oversized group is dropped, not kept");
    }

    #[test]
    fn a_refused_undo_reverts_nothing() {
        let mut d = Doc::new(2, 2);
        d.layers.push(Layer { name: "bobs".into(), owner: Some("bob".into()), visible: true, cels: vec![vec![0; 4]] });
        d.layers[1].cels[0][0] = 1;
        d.push_undo(vec![Change { layer: 1, frame: 0, x: 0, y: 0, old: 0, new: 1 }]);
        d.layers[0].cels[0][3] = 1;
        d.push_undo(vec![Change { layer: 0, frame: 0, x: 1, y: 1, old: 0, new: 1 }]);
        assert!(d.apply_undo(2, "alice").is_err());
        assert_eq!((d.layers[0].cels[0][3], d.undo.len()), (1, 2), "alice's own group stays too");
        assert_eq!(d.apply_undo(1, "alice").unwrap().len(), 1);
    }

    #[test]
    fn composite_at_matches_composite() {
        let mut d = Doc::new(3, 3);
        d.def_color("a", "#ff0000").unwrap();
        d.def_color("b", "#00ff00").unwrap();
        let mut out = Vec::new();
        d.put(1, 1, 1, &mut out);
        d.layers.push(Layer { name: "t".into(), owner: None, visible: true, cels: vec![vec![0; 9]] });
        d.cur_layer = 1;
        d.put(1, 1, 2, &mut out);
        d.put(2, 2, 2, &mut out);
        let full = d.composite(0);
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(d.composite_at(0, x, y), full[(y * 3 + x) as usize]);
            }
        }
    }

    #[test]
    fn put_clips_and_records() {
        let mut d = Doc::new(2, 2);
        let c = d.def_color("c", "#112233").unwrap();
        let mut out = Vec::new();
        d.put(-1, 0, c, &mut out);
        d.put(5, 5, c, &mut out);
        d.put(1, 1, c, &mut out);
        d.put(1, 1, c, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(d.get(1, 1), c);
    }
}
