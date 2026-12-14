use crate::color::{Rgb, RESET};
use base64::Engine;

pub type Pixels = Vec<Vec<Option<Rgb>>>;

pub fn scale(p: &Pixels, s: usize) -> Pixels {
    let s = s.max(1);
    p.iter()
        .flat_map(|row| {
            let wide: Vec<Option<Rgb>> = row.iter().flat_map(|c| std::iter::repeat(*c).take(s)).collect();
            std::iter::repeat(wide).take(s)
        })
        .collect()
}

/// Two pixel rows per terminal row using ▀/▄ with truecolor fg/bg.
/// Every returned line is exactly `width` visible columns.
pub fn halfblock(p: &Pixels) -> Vec<String> {
    let w = p.first().map(|r| r.len()).unwrap_or(0);
    let mut lines = Vec::new();
    for pair in p.chunks(2) {
        let top = &pair[0];
        let bot = pair.get(1);
        let mut s = String::new();
        for x in 0..w {
            let t = top[x];
            let b = bot.and_then(|r| r[x]);
            match (t, b) {
                (None, None) => s.push_str(&format!("{RESET} ")),
                (Some(t), None) => s.push_str(&format!("{RESET}{}▀", t.fg())),
                (None, Some(b)) => s.push_str(&format!("{RESET}{}▄", b.fg())),
                (Some(t), Some(b)) if t == b => s.push_str(&format!("{RESET}{}█", t.fg())),
                (Some(t), Some(b)) => s.push_str(&format!("{}{}▀", t.fg(), b.bg())),
            }
        }
        s.push_str(RESET);
        lines.push(s);
    }
    lines
}

pub fn cell_size(p: &Pixels) -> (usize, usize) {
    let w = p.first().map(|r| r.len()).unwrap_or(0);
    (w, p.len().div_ceil(2))
}

/// Nearest-neighbour upscale to a crisp PNG, `px` image pixels per sprite pixel.
pub fn to_png(p: &Pixels, px: u32) -> Vec<u8> {
    let h = p.len() as u32;
    let w = p.first().map(|r| r.len()).unwrap_or(0) as u32;
    let mut img = image::RgbaImage::new(w * px, h * px);
    for (y, row) in p.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            let rgba = match c {
                Some(Rgb(r, g, b)) => image::Rgba([*r, *g, *b, 255]),
                None => image::Rgba([0, 0, 0, 0]),
            };
            for dy in 0..px {
                for dx in 0..px {
                    img.put_pixel(x as u32 * px + dx, y as u32 * px + dy, rgba);
                }
            }
        }
    }
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = img.write_to(&mut out, image::ImageFormat::Png);
    out.into_inner()
}

/// PNG per mood + an animated GIF cycling through them, `px` image pixels per sprite pixel.
pub fn export_mascot(
    theme: &crate::config::Theme,
    dir: &std::path::Path,
    px: u32,
) -> Result<Vec<std::path::PathBuf>, Box<dyn std::error::Error>> {
    use crate::rpg::Mood;
    use image::codecs::gif::{GifEncoder, Repeat};
    use image::{Delay, Frame};

    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    let mut frames = Vec::new();
    for m in Mood::ALL {
        let png = to_png(&crate::sprites::render(m, theme), px);
        let path = dir.join(format!("{}.png", m.name()));
        std::fs::write(&path, &png)?;
        written.push(path);
        let rgba = image::load_from_memory(&png)?.to_rgba8();
        frames.push(Frame::from_parts(rgba, 0, 0, Delay::from_numer_denom_ms(1100, 1)));
    }
    let gif_path = dir.join("moods.gif");
    let mut enc = GifEncoder::new_with_speed(std::fs::File::create(&gif_path)?, 10);
    enc.set_repeat(Repeat::Infinite)?;
    enc.encode_frames(frames)?;
    written.push(gif_path);
    Ok(written)
}

/// Kitty graphics protocol. C=1 keeps the cursor where it was; q=2 silences replies.
pub fn kitty(png: &[u8], cols: usize, rows: usize) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    let chunks: Vec<&[u8]> = b64.as_bytes().chunks(4096).collect();
    let mut s = String::new();
    for (i, chunk) in chunks.iter().enumerate() {
        let more = if i + 1 < chunks.len() { 1 } else { 0 };
        let data = std::str::from_utf8(chunk).unwrap_or("");
        if i == 0 {
            s.push_str(&format!("\x1b_Ga=T,f=100,c={cols},r={rows},C=1,q=2,m={more};{data}\x1b\\"));
        } else {
            s.push_str(&format!("\x1b_Gm={more};{data}\x1b\\"));
        }
    }
    s
}

/// iTerm2 OSC 1337 inline image sized in cells.
pub fn iterm(png: &[u8], cols: usize, rows: usize) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(png);
    format!(
        "\x1b]1337;File=inline=1;size={};width={cols};height={rows};preserveAspectRatio=0:{b64}\x07",
        png.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halfblock_pairs_rows() {
        let r = Some(Rgb(255, 0, 0));
        let b = Some(Rgb(0, 0, 255));
        let p: Pixels = vec![vec![r, None, r], vec![b, None, r], vec![None, r, None]];
        let lines = halfblock(&p);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains('▀'));
        assert!(lines[0].contains('█'));
        assert_eq!(cell_size(&p), (3, 2));
    }

    #[test]
    fn scale_doubles() {
        let p: Pixels = vec![vec![None, Some(Rgb(1, 2, 3))]];
        let s = scale(&p, 2);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].len(), 4);
    }

    #[test]
    fn png_has_signature() {
        let p: Pixels = vec![vec![Some(Rgb(1, 2, 3))]];
        assert_eq!(&to_png(&p, 4)[..4], b"\x89PNG");
    }
}
