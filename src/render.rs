//! Output: zoomed PNG, ASCII dump, sprite sheet with atlas.

use crate::doc::Doc;
use serde_json::json;
use std::collections::HashMap;
use std::ops::RangeInclusive;

pub fn png_bytes(rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(buf)
}

fn blend(dst: &mut [u8], src: [u8; 4]) {
    let a = src[3] as u32;
    for i in 0..3 {
        dst[i] = ((src[i] as u32 * a + dst[i] as u32 * (255 - a)) / 255) as u8;
    }
    dst[3] = 255;
}

/// `frame_png` lowers the zoom until the image fits this many pixels (64 MB of RGBA).
pub const MAX_FRAME_PIXELS: u64 = 1 << 24;

fn fit(doc: &Doc, mut zoom: u32) -> u32 {
    while zoom > 1 && (doc.w * zoom) as u64 * (doc.h * zoom) as u64 > MAX_FRAME_PIXELS {
        zoom -= 1;
    }
    zoom
}

/// One frame, scaled by `zoom` with nearest-neighbour, on a checkerboard so
/// transparency is visible. `grid` draws a line between pixels when zoom >= 4.
pub fn frame_png(doc: &Doc, frame: usize, zoom: u32, grid: bool) -> Result<Vec<u8>, String> {
    let zoom = fit(doc, zoom.clamp(1, 64));
    let img = doc.composite(frame);
    let (w, h) = (doc.w * zoom, doc.h * zoom);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x / zoom, y / zoom);
            let check = if (px + py) % 2 == 0 { 200u8 } else { 170u8 };
            let mut px_rgba = [check, check, check, 255];
            blend(&mut px_rgba, doc.palette[img[(py * doc.w + px) as usize] as usize]);
            if grid && zoom >= 4 && (x % zoom == 0 || y % zoom == 0) {
                blend(&mut px_rgba, [0, 0, 0, 40]);
            }
            let o = ((y * w + x) * 4) as usize;
            out[o..o + 4].copy_from_slice(&px_rgba);
        }
    }
    png_bytes(&out, w, h)
}

fn glyph(i: u8) -> char {
    match i {
        0 => '.',
        1..=9 => (b'0' + i) as char,
        10..=35 => (b'a' + i - 10) as char,
        36..=61 => (b'A' + i - 36) as char,
        _ => '#',
    }
}

/// Text dump of a region, one character per pixel, with coordinate rulers.
/// An agent can read exact pixels from this.
pub fn ascii(doc: &Doc, frame: usize, region: Option<[u32; 4]>) -> String {
    let img = doc.composite(frame);
    let [rx, ry, rw, rh] = region.unwrap_or([0, 0, doc.w, doc.h]);
    let (x1, y1) = ((rx + rw).min(doc.w), (ry + rh).min(doc.h));
    let mut s = String::from("    ");
    for x in rx..x1 {
        s.push(char::from_digit(x % 10, 10).unwrap_or('?'));
    }
    s.push('\n');
    for y in ry..y1 {
        s.push_str(&format!("{y:>3} "));
        for x in rx..x1 {
            s.push(glyph(img[(y * doc.w + x) as usize]));
        }
        s.push('\n');
    }
    let mut seen: Vec<u8> = Vec::new();
    for y in ry..y1 {
        for x in rx..x1 {
            let i = img[(y * doc.w + x) as usize];
            if i != 0 && !seen.contains(&i) {
                seen.push(i);
            }
        }
    }
    seen.sort_unstable();
    let legend: Vec<String> = seen
        .iter()
        .map(|&i| {
            let name = doc.names.iter().filter(|(_, &v)| v == i).map(|(k, _)| k.as_str()).min().unwrap_or("-");
            let c = doc.palette[i as usize];
            format!("{}={} #{:02x}{:02x}{:02x}", glyph(i), name, c[0], c[1], c[2])
        })
        .collect();
    if !legend.is_empty() {
        s.push_str(&format!("legend: {}\n", legend.join("  ")));
    }
    s
}

/// All frames side by side, plus an atlas that matches the layout.
pub fn sheet(doc: &Doc, scale: u32) -> Result<(Vec<u8>, serde_json::Value), String> {
    let scale = scale.clamp(1, 16);
    let (fw, fh) = (doc.w * scale, doc.h * scale);
    let (sw, sh) = (fw * doc.frames as u32, fh);
    let mut out = vec![0u8; (sw * sh * 4) as usize];
    for f in 0..doc.frames {
        let rgba = doc.rgba(&doc.composite(f));
        for y in 0..fh {
            for x in 0..fw {
                let s = (((y / scale) * doc.w + x / scale) * 4) as usize;
                let o = ((y * sw + f as u32 * fw + x) * 4) as usize;
                out[o..o + 4].copy_from_slice(&rgba[s..s + 4]);
            }
        }
    }
    let frames: Vec<_> =
        (0..doc.frames).map(|f| json!({"index": f, "x": f as u32 * fw, "y": 0, "w": fw, "h": fh})).collect();
    let tags: Vec<_> = doc.tags.iter().map(|t| json!({"name": t.name, "from": t.from, "to": t.to})).collect();
    let atlas = json!({"image": "sheet.png", "frame_w": fw, "frame_h": fh, "frames": frames, "tags": tags});
    Ok((png_bytes(&out, sw, sh)?, atlas))
}

/// The frames an animation plays: all of them, or the range of one tag.
pub fn anim_frames(doc: &Doc, tag: Option<&str>) -> Result<RangeInclusive<usize>, String> {
    let Some(name) = tag else { return Ok(0..=doc.frames - 1) };
    let known: Vec<&str> = doc.tags.iter().map(|t| t.name.as_str()).collect();
    let t = doc.tags.iter().find(|t| t.name == name);
    t.map(|t| t.from..=t.to.min(doc.frames - 1))
        .ok_or_else(|| format!("no tag named '{name}' (tags: {})", known.join(" ")))
}

/// Palette indices of one flattened frame, each pixel repeated `scale` times both ways.
fn scaled(doc: &Doc, frame: usize, scale: u32) -> Vec<u8> {
    let img = doc.composite(frame);
    let mut out = Vec::with_capacity((doc.w * scale * doc.h * scale) as usize);
    for y in 0..doc.h * scale {
        for x in 0..doc.w * scale {
            out.push(img[((y / scale) * doc.w + x / scale) as usize]);
        }
    }
    out
}

/// Looping animated PNG of `frames` at `fps`, with real transparency.
pub fn apng(doc: &Doc, frames: RangeInclusive<usize>, scale: u32, fps: u16) -> Result<Vec<u8>, String> {
    let scale = fit(doc, scale.clamp(1, 16));
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, doc.w * scale, doc.h * scale);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_animated(frames.clone().count() as u32, 0).map_err(|e| e.to_string())?;
        enc.set_frame_delay(1, fps.max(1)).map_err(|e| e.to_string())?;
        enc.set_blend_op(png::BlendOp::Source).map_err(|e| e.to_string())?;
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        for f in frames {
            wr.write_image_data(&doc.rgba(&scaled(doc, f, scale))).map_err(|e| e.to_string())?;
        }
        wr.finish().map_err(|e| e.to_string())?;
    }
    Ok(buf)
}

/// GIF LZW with 8-bit symbols: variable-width codes packed low bit first, table reset when it fills.
fn lzw(data: &[u8]) -> Vec<u8> {
    const CLEAR: u16 = 256;
    let mut out = Vec::new();
    let (mut acc, mut bits) = (0u32, 0u32);
    let mut emit = |code: u16, size: u32| {
        acc |= (code as u32) << bits;
        bits += size;
        while bits > 0 && (bits >= 8 || code == CLEAR + 1) {
            out.push(acc as u8);
            acc >>= 8;
            bits = bits.saturating_sub(8);
        }
    };
    let (mut size, mut next) = (9u32, CLEAR + 2);
    let mut table: HashMap<(u16, u8), u16> = HashMap::new();
    emit(CLEAR, size);
    let mut cur = data[0] as u16;
    for &b in &data[1..] {
        if let Some(&code) = table.get(&(cur, b)) {
            cur = code;
            continue;
        }
        emit(cur, size);
        if next < 4096 {
            table.insert((cur, b), next);
            next += 1;
            // The decoder is one entry behind, so the width grows one code later than the table.
            if next > (1 << size) && size < 12 {
                size += 1;
            }
        } else {
            emit(CLEAR, size);
            table.clear();
            (size, next) = (9, CLEAR + 2);
        }
        cur = b as u16;
    }
    emit(cur, size);
    emit(CLEAR + 1, size);
    out
}

/// Looping GIF of `frames` at `fps`. Index 0 stays transparent; a translucent color becomes opaque.
pub fn gif(doc: &Doc, frames: RangeInclusive<usize>, scale: u32, fps: u16) -> Vec<u8> {
    let scale = fit(doc, scale.clamp(1, 16));
    let size = [((doc.w * scale) as u16).to_le_bytes(), ((doc.h * scale) as u16).to_le_bytes()].concat();
    let mut out = b"GIF89a".to_vec();
    out.extend(&size);
    // A global table of 256 colors, then the Netscape block that loops forever.
    out.extend([0xF7, 0, 0]);
    for i in 0..256 {
        out.extend(&doc.palette.get(i).copied().unwrap_or_default()[..3]);
    }
    out.extend(b"\x21\xFF\x0BNETSCAPE2.0\x03\x01\x00\x00\x00");
    // Viewers treat a delay under 2/100 s as a slow default, so that is the floor.
    let delay = ((100 + fps.max(1) / 2) / fps.max(1)).max(2);
    for f in frames {
        // Each frame clears to transparent first (disposal 2) and treats index 0 as transparent.
        out.extend([0x21, 0xF9, 4, 0b1001]);
        out.extend(delay.to_le_bytes());
        out.extend([0, 0, 0x2C, 0, 0, 0, 0]);
        out.extend(&size);
        out.extend([0, 8]);
        for block in lzw(&scaled(doc, f, scale)).chunks(255) {
            out.push(block.len() as u8);
            out.extend(block);
        }
        out.push(0);
    }
    out.push(0x3B);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::exec;

    fn doc() -> Doc {
        let mut d = Doc::new(4, 3);
        exec(&mut d, "a", "color r #ff0000").unwrap();
        exec(&mut d, "a", "px 1 1 r").unwrap();
        d
    }

    #[test]
    fn ascii_shows_pixels_with_rulers() {
        let s = ascii(&doc(), 0, None);
        assert!(s.starts_with("    0123\n"));
        assert!(s.contains("  1 .1..\n"));
        let part = ascii(&doc(), 0, Some([1, 1, 1, 1]));
        assert_eq!(part, "    1\n  1 1\nlegend: 1=r #ff0000\n");
    }

    #[test]
    fn png_has_zoomed_size() {
        let bytes = frame_png(&doc(), 0, 4, true).unwrap();
        let dec = png::Decoder::new(bytes.as_slice());
        let r = dec.read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (16, 12));
    }

    #[test]
    fn png_zoom_is_lowered_to_fit_the_pixel_limit() {
        let bytes = frame_png(&Doc::new(Doc::MAX_SIDE, Doc::MAX_SIDE), 0, 64, false).unwrap();
        let r = png::Decoder::new(bytes.as_slice()).read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (4096, 4096));
    }

    /// A plain GIF LZW decoder, to read back what `lzw` wrote.
    fn unlzw(data: &[u8]) -> Vec<u8> {
        let mut table: Vec<Vec<u8>> = (0..258).map(|i| vec![i as u8]).collect();
        let (mut out, mut prev): (Vec<u8>, Option<Vec<u8>>) = (Vec::new(), None);
        let (mut acc, mut bits, mut size) = (0u32, 0u32, 9u32);
        for &byte in data {
            acc |= (byte as u32) << bits;
            bits += 8;
            while bits >= size {
                let code = (acc & ((1 << size) - 1)) as usize;
                acc >>= size;
                bits -= size;
                match code {
                    256 => {
                        table.truncate(258);
                        (size, prev) = (9, None);
                        continue;
                    }
                    257 => return out,
                    _ => {}
                }
                let entry = table.get(code).cloned().unwrap_or_else(|| {
                    let mut e = prev.clone().unwrap();
                    e.push(e[0]);
                    e
                });
                out.extend(&entry);
                if let Some(mut p) = prev.take().filter(|_| table.len() < 4096) {
                    p.push(entry[0]);
                    table.push(p);
                }
                prev = Some(entry);
                if table.len() == (1 << size) && size < 12 {
                    size += 1;
                }
            }
        }
        panic!("no end code");
    }

    #[test]
    fn lzw_round_trips_noise_runs_and_a_full_table() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut noise = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let random: Vec<u8> = (0..200_000).map(|_| (noise() % 7) as u8).collect();
        let wide: Vec<u8> = (0..50_000).map(|_| noise() as u8).collect();
        let runs: Vec<u8> = (0..100_000).map(|i| (i / 977) as u8).collect();
        for data in [random, wide, runs, vec![5], vec![0; 4096]] {
            assert!(unlzw(&lzw(&data)) == data, "round trip of {} bytes", data.len());
        }
    }

    #[test]
    fn gif_holds_every_frame_scaled_with_the_delay() {
        let mut d = doc();
        exec(&mut d, "a", "frame dup").unwrap();
        exec(&mut d, "a", "px 2 2 r").unwrap();
        let bytes = gif(&d, 0..=1, 2, 10);
        assert_eq!(&bytes[..10], b"GIF89a\x08\x00\x06\x00");
        assert_eq!(&bytes[13 + 3..13 + 6], &[255, 0, 0], "palette entry 1 is the red");
        let mut at = 13 + 768 + 19;
        for f in 0..2 {
            assert_eq!(&bytes[at..at + 6], &[0x21, 0xF9, 4, 9, 10, 0], "frame {f}: transparent, 10/100 s");
            at += 8 + 10 + 1;
            let mut data = Vec::new();
            while bytes[at] != 0 {
                let n = bytes[at] as usize;
                data.extend(&bytes[at + 1..at + 1 + n]);
                at += n + 1;
            }
            at += 1;
            assert_eq!(unlzw(&data), scaled(&d, f, 2));
        }
        assert_eq!(&bytes[at..], &[0x3B]);
    }

    #[test]
    fn apng_holds_every_frame_and_tags_pick_a_range() {
        let mut d = doc();
        for s in ["frame dup", "px 2 2 r", "frame dup", "tag blink 1 2"] {
            exec(&mut d, "a", s).unwrap();
        }
        assert_eq!(anim_frames(&d, None).unwrap(), 0..=2);
        assert_eq!(anim_frames(&d, Some("blink")).unwrap(), 1..=2);
        assert!(anim_frames(&d, Some("nope")).unwrap_err().contains("tags: blink"));
        let bytes = apng(&d, 1..=2, 3, 8).unwrap();
        let mut r = png::Decoder::new(bytes.as_slice()).read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (12, 9));
        assert_eq!(r.info().animation_control().unwrap().num_frames, 2);
        let mut buf = vec![0; r.output_buffer_size()];
        r.next_frame(&mut buf).unwrap();
        r.next_frame(&mut buf).unwrap();
        assert_eq!(&buf[(6 * 12 + 6) * 4..(6 * 12 + 6) * 4 + 4], &[255, 0, 0, 255], "frame 2 has the pixel at 2,2");
    }

    #[test]
    fn sheet_atlas_matches_layout() {
        let mut d = doc();
        exec(&mut d, "a", "frame dup").unwrap();
        let (bytes, atlas) = sheet(&d, 2).unwrap();
        let r = png::Decoder::new(bytes.as_slice()).read_info().unwrap();
        assert_eq!((r.info().width, r.info().height), (16, 6));
        assert_eq!(atlas["frames"].as_array().unwrap().len(), 2);
        assert_eq!(atlas["frames"][1]["x"], 8);
    }
}
