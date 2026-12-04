//! Craftsmanship checks on the flattened frame. No ML: just the rules from pixel art practice.

use crate::doc::Doc;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub code: &'static str,
    pub x: Option<u32>,
    pub y: Option<u32>,
    pub msg: String,
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.x, self.y) {
            (Some(x), Some(y)) => write!(f, "{} ({x},{y}) {}", self.code, self.msg),
            _ => write!(f, "{} {}", self.code, self.msg),
        }
    }
}

fn luma(c: [u8; 4]) -> i32 {
    (299 * c[0] as i32 + 587 * c[1] as i32 + 114 * c[2] as i32) / 1000
}

const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The flattened frame the rules read.
struct Flat {
    img: Vec<u8>,
    w: i32,
    h: i32,
}

impl Flat {
    /// The color index at a pixel; transparent outside the canvas.
    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            0
        } else {
            self.img[(y * self.w + x) as usize]
        }
    }

    fn cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h).flat_map(|y| (0..self.w).map(move |x| (x, y)))
    }
}

/// Lint one frame. `max_colors` caps the distinct colors in use.
pub fn lint(doc: &Doc, frame: usize, max_colors: Option<usize>) -> Vec<Issue> {
    let g = Flat { img: doc.composite(frame), w: doc.w as i32, h: doc.h as i32 };
    let mut out = Vec::new();
    orphans(&g, &mut out);
    low_contrast(doc, &g, &mut out);
    edge(&g, &mut out);
    // Outline coverage and line craft, only when the artist named a color `outline`.
    if let Some(&ol) = doc.names.get("outline") {
        outline_gap(doc, &g, ol, &mut out);
        doubles(&g, ol, &mut out);
        jaggies(&g, ol, &mut out);
    }
    palette_use(doc, max_colors, &mut out);
    out
}

/// Floating single pixels.
fn orphans(g: &Flat, out: &mut Vec<Issue>) {
    for (x, y) in g.cells() {
        if g.at(x, y) != 0 && N4.iter().all(|&(dx, dy)| g.at(x + dx, y + dy) == 0) {
            out.push(Issue {
                code: "ORPHAN",
                x: Some(x as u32),
                y: Some(y as u32),
                msg: "isolated pixel touches nothing; join it to a shape or remove it".into(),
            });
        }
    }
}

/// Touching colors that are too close in value read as noise.
fn low_contrast(doc: &Doc, g: &Flat, out: &mut Vec<Issue>) {
    let outline = doc.names.get("outline").copied();
    let mut close: BTreeMap<(u8, u8), usize> = BTreeMap::new();
    for (x, y) in g.cells() {
        let a = g.at(x, y);
        for (dx, dy) in [(1, 0), (0, 1)] {
            let b = g.at(x + dx, y + dy);
            if a != 0 && b != 0 && a != b && outline != Some(a) && outline != Some(b) {
                let d = (luma(doc.palette[a as usize]) - luma(doc.palette[b as usize])).abs();
                if d < 10 {
                    *close.entry((a.min(b), a.max(b))).or_default() += 1;
                }
            }
        }
    }
    for ((a, b), n) in close {
        out.push(Issue {
            code: "LOW_CONTRAST",
            x: None,
            y: None,
            msg: format!("colors {a} and {b} touch in {n} places and differ by under 10 in brightness"),
        });
    }
}

/// Pixels on the canvas border may be clipped.
fn edge(g: &Flat, out: &mut Vec<Issue>) {
    let (w, h) = (g.w, g.h);
    let edge = g.cells().filter(|&(x, y)| (x == 0 || y == 0 || x == w - 1 || y == h - 1) && g.at(x, y) != 0).count();
    if edge > 0 {
        out.push(Issue {
            code: "EDGE",
            x: None,
            y: None,
            msg: format!("{edge} opaque pixels touch the canvas border; the art may be clipped"),
        });
    }
}

/// Opaque fill pixels that touch transparency inside the canvas without the outline color between.
fn outline_gap(doc: &Doc, g: &Flat, ol: u8, out: &mut Vec<Issue>) {
    let (w, h) = (g.w, g.h);
    let gaps: Vec<(i32, i32)> = g
        .cells()
        .filter(|&(x, y)| {
            let c = g.at(x, y);
            c != 0
                && c != ol
                && doc.palette[c as usize][3] == 255
                && N4.iter().any(|&(dx, dy)| {
                    g.at(x + dx, y + dy) == 0 && x + dx >= 0 && y + dy >= 0 && x + dx < w && y + dy < h
                })
        })
        .collect();
    if let Some(&(x, y)) = gaps.first() {
        out.push(Issue {
            code: "OUTLINE_GAP",
            x: Some(x as u32),
            y: Some(y as u32),
            msg: format!("{} pixels touch transparency without the outline color", gaps.len()),
        });
    }
}

/// A corner pixel of an L whose one arm is a single pixel: the step of a stair drawn two pixels thick.
/// A corner that touches a fill color stays: the outline needs it to close the shape.
fn doubles(g: &Flat, ol: u8, out: &mut Vec<Issue>) {
    let is = |x: i32, y: i32| g.at(x, y) == ol;
    let arm = |x: i32, y: i32, dx: i32, dy: i32| (1..).take_while(|&k| is(x + dx * k, y + dy * k)).count();
    let doubles: Vec<(i32, i32)> = g
        .cells()
        .filter(|&(x, y)| {
            is(x, y)
                && N4.iter().all(|&(ex, ey)| [0, ol].contains(&g.at(x + ex, y + ey)))
                && [(1, 1), (1, -1), (-1, 1), (-1, -1)].iter().any(|&(dx, dy)| {
                    is(x + dx, y)
                        && is(x, y + dy)
                        && !is(x + dx, y + dy)
                        && !is(x - dx, y)
                        && !is(x, y - dy)
                        && (arm(x, y, dx, 0) == 1 || arm(x, y, 0, dy) == 1)
                })
        })
        .collect();
    if let Some(&(x, y)) = doubles.first() {
        out.push(Issue {
            code: "DOUBLE",
            x: Some(x as u32),
            y: Some(y as u32),
            msg: format!(
                "{} outline pixels fill the corner of a stair step; remove them so the line is one pixel thick",
                doubles.len()
            ),
        });
    }
}

/// A staircase of runs, row by row then column by column, where one run is much shorter than both neighbours.
fn jaggies(g: &Flat, ol: u8, out: &mut Vec<Issue>) {
    let (w, h) = (g.w, g.h);
    let is = |x: i32, y: i32| g.at(x, y) == ol;
    let mut jaggies: Vec<(i32, i32)> = Vec::new();
    for steep in [false, true] {
        let (rows, cols) = if steep { (w, h) } else { (h, w) };
        let get = |r: i32, c: i32| if steep { is(r, c) } else { is(c, r) };
        let run = |r: i32, c: i32, step: i32| -> i32 {
            if !get(r, c) || get(r, c - step) {
                return 0;
            }
            (0..).take_while(|&k| get(r, c + step * k)).count() as i32
        };
        for r in 1..rows - 1 {
            for c in 0..cols {
                let len = run(r, c, 1);
                let end = c + len - 1;
                let down_right = (run(r - 1, c - 1, -1), run(r + 1, end + 1, 1));
                let down_left = (run(r - 1, end + 1, 1), run(r + 1, c - 1, -1));
                if len > 0 && [down_right, down_left].iter().any(|&(a, b)| len + 2 <= a.min(b)) {
                    jaggies.push(if steep { (r, c) } else { (c, r) });
                }
            }
        }
    }
    if let Some(&(x, y)) = jaggies.first() {
        out.push(Issue {
            code: "JAGGY",
            x: Some(x as u32),
            y: Some(y as u32),
            msg: format!(
                "{} outline runs are 2 or more pixels shorter than both neighbours in a staircase; even out the run lengths",
                jaggies.len()
            ),
        });
    }
}

/// Palette hygiene across all layers and frames.
fn palette_use(doc: &Doc, max_colors: Option<usize>, out: &mut Vec<Issue>) {
    let mut used = vec![false; doc.palette.len()];
    for l in &doc.layers {
        for cel in &l.cels {
            for &p in cel {
                used[p as usize] = true;
            }
        }
    }
    let unused: Vec<String> =
        used.iter().enumerate().skip(1).filter(|(_, u)| !**u).map(|(i, _)| i.to_string()).collect();
    if !unused.is_empty() {
        out.push(Issue {
            code: "UNUSED_COLOR",
            x: None,
            y: None,
            msg: format!("{} palette colors are never used: {}", unused.len(), unused.join(" ")),
        });
    }
    if let Some(max) = max_colors {
        let n = used.iter().skip(1).filter(|u| **u).count();
        if n > max {
            out.push(Issue {
                code: "TOO_MANY_COLORS",
                x: None,
                y: None,
                msg: format!("{n} colors in use, limit is {max}"),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::exec;

    fn doc(script: &str) -> Doc {
        let mut d = Doc::new(8, 8);
        for s in script.lines() {
            exec(&mut d, "a", s).unwrap();
        }
        d
    }

    fn codes(d: &Doc) -> Vec<&'static str> {
        lint(d, 0, None).iter().map(|i| i.code).collect()
    }

    #[test]
    fn finds_orphans_but_not_attached_pixels() {
        let d = doc("color r #ff0000\nrect 2 2 3 3 r fill\npx 6 6 r");
        let issues = lint(&d, 0, None);
        let orphans: Vec<_> = issues.iter().filter(|i| i.code == "ORPHAN").collect();
        assert_eq!(orphans.len(), 1);
        assert_eq!((orphans[0].x, orphans[0].y), (Some(6), Some(6)));
    }

    #[test]
    fn flags_close_colors_and_unused() {
        let d = doc("color a #808080\ncolor b #838383\ncolor z #ffffff\nrect 2 2 2 2 a fill\nrect 4 2 2 2 b fill");
        let c = codes(&d);
        assert!(c.contains(&"LOW_CONTRAST"));
        assert!(c.contains(&"UNUSED_COLOR"));
        assert_eq!(c.iter().filter(|x| **x == "UNUSED_COLOR").count(), 1);
    }

    #[test]
    fn edge_and_color_limit() {
        let d = doc("color a #ff0000\ncolor b #00ff00\nrect 0 0 4 4 a fill\nrect 4 4 3 3 b fill");
        assert!(codes(&d).contains(&"EDGE"));
        assert!(lint(&d, 0, Some(1)).iter().any(|i| i.code == "TOO_MANY_COLORS"));
    }

    #[test]
    fn outline_gap_only_with_named_outline() {
        let d = doc("color a #ff0000\nrect 2 2 3 3 a fill");
        assert!(!codes(&d).contains(&"OUTLINE_GAP"));
        let d = doc("color a #ff0000\ncolor outline #000000\nrect 2 2 3 3 a fill");
        assert!(codes(&d).contains(&"OUTLINE_GAP"));
        let d = doc("color a #ff0000\ncolor outline #000000\nrect 2 2 3 3 a fill\noutline outline");
        assert!(!codes(&d).contains(&"OUTLINE_GAP"));
    }

    #[test]
    fn dark_colors_touching_the_outline_are_not_low_contrast() {
        let d = doc("color outline #1a1022\ncolor dark #201428\nrect 2 2 3 3 dark fill\noutline outline");
        assert!(!codes(&d).contains(&"LOW_CONTRAST"));
    }

    #[test]
    fn translucent_pixels_need_no_outline() {
        let d = doc("color outline #000000\ncolor sh #00000044\nrect 2 2 3 3 sh fill");
        assert!(!codes(&d).contains(&"OUTLINE_GAP"));
    }

    #[test]
    fn doubled_pixels_are_stair_corners_not_box_corners() {
        let stair = doc("color outline #000000\npx 2 2 outline\npx 2 3 outline\npx 3 3 outline\npx 3 4 outline");
        let hit = lint(&stair, 0, None).into_iter().find(|i| i.code == "DOUBLE").unwrap();
        assert_eq!((hit.x, hit.y), (Some(2), Some(3)));
        assert!(hit.msg.starts_with("2 outline pixels"));
        let thin = doc("color outline #000000\npx 2 2 outline\npx 3 3 outline\npx 4 4 outline");
        assert!(!codes(&thin).contains(&"DOUBLE"));
        let boxed =
            doc("color a #ff0000\ncolor outline #000000\nrect 1 1 5 5 outline\nrect 3 3 2 2 a fill\noutline outline");
        assert!(!codes(&boxed).contains(&"DOUBLE"));
        let shape = "color a #ff0000\ncolor outline #000000\npx 2 2 a\nrect 2 3 2 1 a\nrect 2 4 3 1 a\n";
        assert!(!codes(&doc(&format!("{shape}outline outline"))).contains(&"DOUBLE"), "inner corners close the shape");
        assert!(codes(&doc(&format!("{shape}outline outline diag=true"))).contains(&"DOUBLE"));
    }

    #[test]
    fn jaggy_is_a_run_much_shorter_than_both_neighbours() {
        let kink = "color outline #000000\nrect 0 1 3 1 outline\npx 3 2 outline\nrect 4 3 3 1 outline";
        let hit = lint(&doc(kink), 0, None).into_iter().find(|i| i.code == "JAGGY").unwrap();
        assert_eq!((hit.x, hit.y), (Some(3), Some(2)));
        let steep = "color outline #000000\nrect 5 0 1 3 outline\npx 4 3 outline\nrect 3 4 1 3 outline";
        assert!(codes(&doc(steep)).contains(&"JAGGY"));
        let even = "color outline #000000\nrect 0 1 3 1 outline\nrect 3 2 2 1 outline\nrect 5 3 3 1 outline";
        assert!(!codes(&doc(even)).contains(&"JAGGY"));
        assert!(!codes(&doc("color outline #000000\nline 1 1 6 3 outline\nellipse 4 5 2 2 outline")).contains(&"JAGGY"));
    }

    #[test]
    fn clean_art_has_no_issues() {
        let d = doc("color a #ff0000\ncolor outline #000000\nrect 2 2 3 3 a fill\noutline outline");
        assert!(lint(&d, 0, None).is_empty());
    }
}
