//! Read an Aseprite file (.aseprite, .ase) and turn it into pxd statements, so an import is ordinary log events.

use std::collections::BTreeSet;

const EARLY: &str = "the Aseprite file ends early";
const BAD: &str = "the Aseprite file has bad compressed data";
/// Layers x frames x pixels an import may hold, so a hostile header cannot ask for gigabytes.
const MAX_CELLS: usize = 1 << 26;

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let s = self.at.checked_add(n).and_then(|end| self.b.get(self.at..end)).ok_or(EARLY)?;
        self.at += n;
        Ok(s)
    }

    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, String> {
        let s = self.take(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }

    fn u32(&mut self) -> Result<u32, String> {
        let s = self.take(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn string(&mut self) -> Result<String, String> {
        let n = self.u16()? as usize;
        Ok(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

/// Deflate bit reader: bits come low first out of each byte.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    buf: u32,
    n: u32,
}

/// A canonical Huffman code: how many codes each length has, and the symbols in code order.
struct Huff {
    count: [u16; 16],
    symbol: Vec<u16>,
}

fn huff(lengths: &[u8]) -> Huff {
    let mut count = [0u16; 16];
    lengths.iter().for_each(|&l| count[l as usize] += 1);
    let mut next = [0u16; 16];
    for l in 1..15 {
        next[l + 1] = next[l] + count[l];
    }
    let mut symbol = vec![0u16; lengths.len()];
    for (s, &l) in lengths.iter().enumerate().filter(|(_, &l)| l != 0) {
        symbol[next[l as usize] as usize] = s as u16;
        next[l as usize] += 1;
    }
    Huff { count, symbol }
}

const LEN_BASE: [u16; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_EXTRA: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DIST_EXTRA: [u32; 30] =
    [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const CODE_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

impl Bits<'_> {
    fn bits(&mut self, need: u32) -> Result<u32, String> {
        while self.n < need {
            self.buf |= (*self.data.get(self.at).ok_or(EARLY)? as u32) << self.n;
            self.at += 1;
            self.n += 8;
        }
        let v = self.buf & ((1 << need) - 1);
        self.buf >>= need;
        self.n -= need;
        Ok(v)
    }

    fn decode(&mut self, h: &Huff) -> Result<usize, String> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= self.bits(1)? as i32;
            let count = h.count[len] as i32;
            if code - count < first {
                return h.symbol.get((index + code - first) as usize).map(|&s| s as usize).ok_or_else(|| BAD.into());
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(BAD.into())
    }

    /// One Huffman block: literals and back references until the end symbol.
    fn block(&mut self, lit: &Huff, dist: &Huff, out: &mut Vec<u8>, want: usize) -> Result<(), String> {
        loop {
            match self.decode(lit)? {
                256 => return Ok(()),
                sym @ 0..=255 => out.push(sym as u8),
                sym => {
                    let i = sym - 257;
                    let len = *LEN_BASE.get(i).ok_or(BAD)? as usize + self.bits(LEN_EXTRA[i])? as usize;
                    let d = self.decode(dist)?;
                    let back = *DIST_BASE.get(d).ok_or(BAD)? as usize + self.bits(DIST_EXTRA[d])? as usize;
                    if back > out.len() {
                        return Err(BAD.into());
                    }
                    (0..len).for_each(|_| out.push(out[out.len() - back]));
                }
            }
            if out.len() > want {
                return Err(BAD.into());
            }
        }
    }
}

/// Unpack a zlib stream that must hold exactly `want` bytes.
fn inflate(data: &[u8], want: usize) -> Result<Vec<u8>, String> {
    let mut s = Bits { data: data.get(2..).ok_or(EARLY)?, at: 0, buf: 0, n: 0 };
    let mut out = Vec::with_capacity(want.min(1 << 20));
    loop {
        let last = s.bits(1)?;
        match s.bits(2)? {
            0 => {
                (s.buf, s.n) = (0, 0);
                let head = s.data.get(s.at..s.at + 4).ok_or(EARLY)?;
                let start = s.at + 4;
                let end = start + u16::from_le_bytes([head[0], head[1]]) as usize;
                out.extend(s.data.get(start..end).ok_or(EARLY)?);
                s.at = end;
            }
            1 => {
                let lens: Vec<u8> = (0..288)
                    .map(|i| [8, 9, 7, 8][(i >= 144) as usize + (i >= 256) as usize + (i >= 280) as usize])
                    .collect();
                s.block(&huff(&lens), &huff(&[5; 30]), &mut out, want)?;
            }
            2 => {
                let (nlit, ndist, ncode) =
                    (s.bits(5)? as usize + 257, s.bits(5)? as usize + 1, s.bits(4)? as usize + 4);
                let mut code_lens = [0u8; 19];
                for &o in CODE_ORDER.iter().take(ncode) {
                    code_lens[o] = s.bits(3)? as u8;
                }
                let code = huff(&code_lens);
                let mut lens: Vec<u8> = Vec::new();
                while lens.len() < nlit + ndist {
                    let (value, repeat) = match s.decode(&code)? {
                        v @ 0..=15 => (v as u8, 1),
                        16 => (*lens.last().ok_or(BAD)?, 3 + s.bits(2)?),
                        17 => (0, 3 + s.bits(3)?),
                        _ => (0, 11 + s.bits(7)?),
                    };
                    lens.extend((0..repeat).map(|_| value));
                }
                if lens.len() != nlit + ndist {
                    return Err(BAD.into());
                }
                s.block(&huff(&lens[..nlit]), &huff(&lens[nlit..]), &mut out, want)?;
            }
            _ => return Err(BAD.into()),
        }
        if out.len() > want {
            return Err(BAD.into());
        }
        if last == 1 {
            break;
        }
    }
    if out.len() == want {
        Ok(out)
    } else {
        Err(BAD.into())
    }
}

struct AseLayer {
    name: String,
    visible: bool,
    background: bool,
    opacity: u32,
    image: bool,
}

struct Cel {
    layer: usize,
    frame: usize,
    x: i32,
    y: i32,
    w: usize,
    opacity: u32,
    /// Pixels as stored: 4, 2 or 1 bytes each by color depth.
    data: Vec<u8>,
}

/// A layer or tag name as one pxd token, different from every name in `taken`.
fn token(name: &str, taken: &mut BTreeSet<String>) -> String {
    let clean: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    let clean = if clean.is_empty() { "unnamed".to_string() } else { clean };
    let unique =
        (1..).map(|n| if n == 1 { clean.clone() } else { format!("{clean}_{n}") }).find(|c| !taken.contains(c));
    let unique = unique.unwrap_or(clean);
    taken.insert(unique.clone());
    unique
}

/// The pxd script that rebuilds the sprite: canvas, one shared layer per image layer, frames, pixels, tags.
/// Blend modes and frame durations are dropped; layer and cel opacity go into the color alpha.
pub fn to_script(bytes: &[u8]) -> Result<String, String> {
    let mut r = Reader { b: bytes, at: 0 };
    r.u32()?;
    if r.u16()? != 0xA5E0 {
        return Err("not an Aseprite file (.aseprite or .ase)".into());
    }
    let (frames, w, h, depth, flags) = (r.u16()? as usize, r.u16()? as i32, r.u16()? as i32, r.u16()?, r.u32()?);
    r.take(10)?;
    let transparent = r.u8()?;
    let bpp = match depth {
        32 => 4,
        16 => 2,
        8 => 1,
        d => return Err(format!("unknown color depth {d}")),
    };
    if !(1..=512).contains(&w) || !(1..=512).contains(&h) {
        return Err(format!("the sprite is {w}x{h}; a pxd canvas is at most 512 on a side"));
    }
    r.at = 128;
    let (mut layers, mut cels): (Vec<AseLayer>, Vec<Cel>) = Default::default();
    let mut tags: Vec<(String, u16, u16)> = Vec::new();
    let (mut palette, mut old_palette) = (vec![None::<[u8; 4]>; 256], vec![None::<[u8; 4]>; 256]);
    for frame in 0..frames {
        let start = r.at;
        let size = r.u32()? as usize;
        if r.u16()? != 0xF1FA {
            return Err(format!("frame {frame} is damaged"));
        }
        let old_count = r.u16()? as u32;
        r.take(4)?;
        let new_count = r.u32()?;
        for _ in 0..if new_count != 0 { new_count } else { old_count } {
            let chunk_start = r.at;
            let (chunk_size, kind) = (r.u32()? as usize, r.u16()?);
            let body = chunk_size.checked_sub(6).ok_or("a chunk is damaged")?;
            let mut c = Reader { b: r.take(body)?, at: 0 };
            r.at = chunk_start + chunk_size;
            match kind {
                0x2004 => {
                    let (layer_flags, layer_kind) = (c.u16()?, c.u16()?);
                    c.take(8)?;
                    let opacity = c.u8()? as u32;
                    c.take(3)?;
                    if layer_kind == 2 {
                        return Err("tilemap layers are not supported; convert them to image layers in Aseprite".into());
                    }
                    let background = layer_flags & 8 != 0;
                    layers.push(AseLayer {
                        name: c.string()?,
                        visible: layer_flags & 1 != 0,
                        background,
                        opacity: if flags & 1 != 0 && !background { opacity } else { 255 },
                        image: layer_kind == 0,
                    });
                }
                0x2005 => {
                    let (layer, x, y, opacity, cel_kind) =
                        (c.u16()? as usize, c.u16()? as i16 as i32, c.u16()? as i16 as i32, c.u8()? as u32, c.u16()?);
                    c.take(7)?;
                    if cel_kind == 1 {
                        let from = c.u16()? as usize;
                        if let Some(i) = cels.iter().position(|o| o.layer == layer && o.frame == from) {
                            let linked = Cel { frame, data: cels[i].data.clone(), ..cels[i] };
                            cels.push(linked);
                        }
                        continue;
                    }
                    let (cw, ch) = (c.u16()? as usize, c.u16()? as usize);
                    if cw > 4096 || ch > 4096 {
                        return Err(format!("a cel is {cw}x{ch}, too large to import"));
                    }
                    let data = match cel_kind {
                        0 => c.take(cw * ch * bpp)?.to_vec(),
                        2 => inflate(&c.b[c.at..], cw * ch * bpp)?,
                        _ => {
                            return Err(
                                "tilemap cels are not supported; convert them to image layers in Aseprite".into()
                            )
                        }
                    };
                    cels.push(Cel { layer, frame, x, y, w: cw, opacity, data });
                }
                0x2019 => {
                    c.u32()?;
                    let (first, last) = (c.u32()? as usize, c.u32()? as usize);
                    c.take(8)?;
                    for i in first..=last {
                        let named = c.u16()? & 1 != 0;
                        let s = c.take(4)?;
                        if let Some(slot) = palette.get_mut(i) {
                            *slot = Some([s[0], s[1], s[2], s[3]]);
                        }
                        if named {
                            c.string()?;
                        }
                    }
                }
                0x0004 => {
                    let mut i = 0usize;
                    for _ in 0..c.u16()? {
                        i += c.u8()? as usize;
                        let n = c.u8()? as usize;
                        for _ in 0..if n == 0 { 256 } else { n } {
                            let s = c.take(3)?;
                            if let Some(slot) = old_palette.get_mut(i) {
                                *slot = Some([s[0], s[1], s[2], 255]);
                            }
                            i += 1;
                        }
                    }
                }
                0x2018 => {
                    let n = c.u16()?;
                    c.take(8)?;
                    for _ in 0..n {
                        let (from, to) = (c.u16()?, c.u16()?);
                        c.take(13)?;
                        tags.push((c.string()?, from, to));
                    }
                }
                _ => {}
            }
        }
        r.at = start + size;
    }
    if palette.iter().all(Option::is_none) {
        palette = old_palette;
    }
    if layers.iter().filter(|l| l.image).count().max(1) * frames.max(1) * (w * h) as usize > MAX_CELLS {
        return Err("the sprite has too many layers and frames to import".into());
    }

    let mut taken = BTreeSet::from(["base".to_string()]);
    let names: Vec<String> = layers.iter().map(|l| token(&l.name, &mut taken)).collect();
    let mut out = vec![format!("canvas {w} {h}")];
    out.extend(layers.iter().zip(&names).filter(|(l, _)| l.image).map(|(_, n)| format!("layer add {n} shared")));
    out.extend((1..frames).map(|_| "frame add".to_string()));
    let (mut cur_layer, mut cur_frame, mut colors) = (usize::MAX, usize::MAX, BTreeSet::new());
    cels.sort_by_key(|c| (c.frame, c.layer));
    for cel in &cels {
        let Some(layer) = layers.get(cel.layer).filter(|l| l.image) else { continue };
        // One pixel as #hex, or None when it is transparent or outside the canvas.
        let color = |col: usize, row: usize| -> Result<Option<String>, String> {
            let (x, y) = (cel.x + col as i32, cel.y + row as i32);
            let p = &cel.data[(row * cel.w + col) * bpp..][..bpp];
            let [red, green, blue, alpha] = match bpp {
                4 => [p[0], p[1], p[2], p[3]],
                2 => [p[0], p[0], p[0], p[1]],
                _ if p[0] == transparent && !layer.background => [0; 4],
                _ => palette[p[0] as usize].ok_or_else(|| format!("palette color {} is used but not defined", p[0]))?,
            };
            let alpha = (alpha as u32 * cel.opacity * layer.opacity + 32512) / 65025;
            Ok(match alpha {
                _ if x < 0 || y < 0 || x >= w || y >= h => None,
                0 => None,
                255 => Some(format!("#{red:02x}{green:02x}{blue:02x}")),
                a => Some(format!("#{red:02x}{green:02x}{blue:02x}{a:02x}")),
            })
        };
        let mut rows = Vec::new();
        for row in 0..cel.data.len() / bpp / cel.w.max(1) {
            let mut col = 0;
            while col < cel.w {
                let here = color(col, row)?;
                let mut end = col + 1;
                while end < cel.w && here.is_some() && color(end, row)? == here {
                    end += 1;
                }
                if let Some(hex) = here {
                    rows.push(format!("rect {} {} {} 1 {hex} fill", cel.x + col as i32, cel.y + row as i32, end - col));
                    colors.insert(hex);
                }
                col = end;
            }
        }
        if rows.is_empty() {
            continue;
        }
        if cur_layer != cel.layer {
            out.push(format!("layer use {}", names[cel.layer]));
        }
        if cur_frame != cel.frame {
            out.push(format!("frame use {}", cel.frame));
        }
        (cur_layer, cur_frame) = (cel.layer, cel.frame);
        out.extend(rows);
    }
    if colors.len() > 255 {
        return Err(format!("the sprite uses {} colors; a pxd palette holds 255", colors.len()));
    }
    out.extend(
        layers.iter().zip(&names).filter(|(l, _)| l.image && !l.visible).map(|(_, n)| format!("layer hide {n}")),
    );
    let mut tag_names = BTreeSet::new();
    for (name, from, to) in &tags {
        if from <= to && (*to as usize) < frames {
            out.push(format!("tag {} {from} {to}", token(name, &mut tag_names)));
        }
    }
    if frames > 1 {
        out.push("frame use 0".into());
    }
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Project;

    fn hex(s: &str) -> Vec<u8> {
        (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
    }

    /// The pixels red, red, blue, transparent as RGBA, packed by zlib at level 9.
    const TWO_BY_TWO: &str = "78dafbcfc0f0ff3f1043280606003cd305fb";

    #[test]
    fn inflate_reads_stored_fixed_and_dynamic_blocks() {
        let stored = hex("7801011000efff000102030405060708090a0b0c0d0e0f02b80079");
        assert_eq!(inflate(&stored, 16).unwrap(), (0..16).collect::<Vec<u8>>());
        let fixed = hex("78da636067e460e264e662e166e5616318e58c72a8c3010074ab0e0c");
        assert_eq!(inflate(&fixed, 600).unwrap(), (0..600).map(|i| (i * 7 % 13) as u8).collect::<Vec<u8>>());
        let dynamic = hex(concat!(
            "78da258ec111002108c4fe56616b5910edbf825b38c75194643589382245c071190a76088fe7e3b498eef5c6f1e253cf860cabef",
            "77f34899c34f235476d069838af560399b9f164594341ef67ecb46ee7db41a8b890d673a985b98bf75baf25b8cfba40eb93faaf9",
            "ad1c447e512051a7"
        ));
        let mut x = 249u64;
        let text: Vec<u8> = (0..220)
            .map(|_| {
                x = (x * 1103515245 + 12345) & 0x7fff_ffff;
                b"aaaaaaaaaaaabbbbbbccccdddee fgh\n"[(x >> 8) as usize % 32]
            })
            .collect();
        assert_eq!(inflate(&dynamic, 220).unwrap(), text);
        assert!(inflate(&dynamic, 219).is_err(), "more data than the cel holds");
        assert!(inflate(&dynamic[..60], 220).is_err());
    }

    fn chunk(kind: u16, body: &[u8]) -> Vec<u8> {
        [&(body.len() as u32 + 6).to_le_bytes()[..], &kind.to_le_bytes(), body].concat()
    }

    fn text(s: &str) -> Vec<u8> {
        [&(s.len() as u16).to_le_bytes()[..], s.as_bytes()].concat()
    }

    fn layer(flags: u16, kind: u16, opacity: u8, name: &str) -> Vec<u8> {
        let body = [&flags.to_le_bytes()[..], &kind.to_le_bytes(), &[0; 8], &[opacity, 0, 0, 0], &text(name)].concat();
        chunk(0x2004, &body)
    }

    fn cel(layer: u16, x: i16, y: i16, kind: u16, rest: &[u8]) -> Vec<u8> {
        let place = [layer.to_le_bytes(), x.to_le_bytes(), y.to_le_bytes()].concat();
        chunk(0x2005, &[&place[..], &[255], &kind.to_le_bytes(), &[0; 7], rest].concat())
    }

    fn sprite(depth: u16, (w, h): (u16, u16), flags: u32, frames: &[Vec<Vec<u8>>]) -> Vec<u8> {
        let mut f = vec![0u8; 128];
        for (at, v) in [(4, 0xA5E0), (6, frames.len() as u16), (8, w), (10, h), (12, depth), (14, flags as u16)] {
            f[at..at + 2].copy_from_slice(&v.to_le_bytes());
        }
        for chunks in frames {
            let body = chunks.concat();
            f.extend((body.len() as u32 + 16).to_le_bytes());
            f.extend(0xF1FAu16.to_le_bytes());
            f.extend((chunks.len() as u16).to_le_bytes());
            f.extend([100, 0, 0, 0, 0, 0, 0, 0]);
            f.extend(body);
        }
        f
    }

    /// 6x5 RGBA, two frames: a visible layer, a group, a hidden half-opaque layer, a linked cel and a tag.
    fn rgba_sprite() -> Vec<u8> {
        let packed = [&[2u8, 0, 2, 0][..], &hex(TWO_BY_TWO)].concat();
        let raw = [2u8, 0, 1, 0, 255, 255, 255, 255, 0, 255, 0, 255];
        let tag = [&[1u8, 0][..], &[0; 8], &[0, 0, 1, 0], &[0; 13], &text("walk cycle")].concat();
        let first = vec![
            layer(1, 0, 255, "Body"),
            layer(1, 1, 255, "Group"),
            layer(0, 0, 128, "FX glow"),
            cel(0, 1, 1, 2, &packed),
            cel(2, -1, 0, 0, &raw),
            chunk(0x2018, &tag),
        ];
        sprite(32, (6, 5), 1, &[first, vec![cel(0, 1, 1, 1, &[0, 0])]])
    }

    #[test]
    fn rgba_sprite_becomes_a_script_that_rebuilds_it() {
        let script = to_script(&rgba_sprite()).unwrap();
        let want = [
            "canvas 6 5",
            "layer add Body shared",
            "layer add FX_glow shared",
            "frame add",
            "layer use Body",
            "frame use 0",
            "rect 1 1 2 1 #ff0000 fill",
            "rect 1 2 1 1 #0000ff fill",
            "layer use FX_glow",
            "rect 0 0 1 1 #00ff0080 fill",
            "layer use Body",
            "frame use 1",
            "rect 1 1 2 1 #ff0000 fill",
            "rect 1 2 1 1 #0000ff fill",
            "layer hide FX_glow",
            "tag walk_cycle 0 1",
            "frame use 0",
        ];
        assert_eq!(script.lines().collect::<Vec<_>>(), want);
        let mut p = Project::memory();
        assert!(p.run("a", &script).iter().all(|e| e.ok));
        let (first, second) = (p.doc.composite(0), p.doc.composite(1));
        assert_eq!(first, second, "the linked cel shows the same pixels");
        assert_eq!((first[6 + 1], first[6 + 2], first[12 + 1], first[12 + 2], first[0]), (1, 1, 2, 0, 0));
        assert_eq!(p.doc.palette[1], [255, 0, 0, 255]);
    }

    #[test]
    fn indexed_sprite_uses_the_palette_and_keeps_the_background_opaque() {
        let old_palette = [1u8, 0, 0, 3, 0, 0, 0, 255, 0, 0, 0, 255, 0];
        let row = |a: u8, b: u8| [2u8, 0, 1, 0, a, b];
        let chunks = vec![
            chunk(0x0004, &old_palette),
            layer(9, 0, 255, "Background"),
            layer(1, 0, 255, "base"),
            cel(0, 0, 0, 0, &row(0, 1)),
            cel(1, 0, 0, 0, &row(0, 2)),
        ];
        let want = [
            "canvas 2 1",
            "layer add Background shared",
            "layer add base_2 shared",
            "layer use Background",
            "frame use 0",
            "rect 0 0 1 1 #000000 fill",
            "rect 1 0 1 1 #ff0000 fill",
            "layer use base_2",
            "rect 1 0 1 1 #00ff00 fill",
        ];
        assert_eq!(to_script(&sprite(8, (2, 1), 0, &[chunks])).unwrap().lines().collect::<Vec<_>>(), want);
        let undefined = sprite(8, (2, 1), 0, &[vec![layer(1, 0, 255, "L"), cel(0, 0, 0, 0, &row(0, 7))]]);
        assert!(to_script(&undefined).unwrap_err().contains("palette color 7"));
    }

    #[test]
    fn damaged_files_are_errors_not_panics() {
        let file = rgba_sprite();
        assert!(to_script(b"GIF89a").is_err());
        assert!(to_script(&file[..file.len() - 1]).is_err());
        assert!(to_script(&sprite(32, (600, 5), 0, &[vec![]])).unwrap_err().contains("at most 512"));
        for n in 0..file.len() {
            let _ = to_script(&file[..n]);
        }
        for i in 0..file.len() {
            for v in [0, 1, 0x7F, 0x80, 0xFF] {
                let mut bent = file.clone();
                bent[i] = v;
                let _ = to_script(&bent);
            }
        }
    }
}
