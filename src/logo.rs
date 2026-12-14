//! The LyraLine wordmark: neon script "Lyra" + wide "LINE".
//!
//! `assets/logo/wordmark.png` is a two-channel mask (red = "Lyra",
//! green = "LINE"), made by `scripts/logo/render-logo.mjs`. Here it is
//! tinted with the theme: a glowing PNG for image terminals, or a shaded
//! half-block version for text-only ones.

use crate::color::Rgb;
use crate::config::Theme;
use crate::graphics::{self, Pixels};
use image::{imageops, GrayImage, Rgba, RgbaImage};

const MASK: &[u8] = include_bytes!("../assets/logo/wordmark.png");

/// The mask cropped to its ink, as (script, caps) coverage images.
fn mask() -> (GrayImage, GrayImage) {
    let img = image::load_from_memory(MASK).expect("bundled wordmark").to_rgb8();
    let (w, h) = img.dimensions();
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for (x, y, p) in img.enumerate_pixels() {
        if p[0].max(p[1]) > 12 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    let (cw, ch) = (x1.saturating_sub(x0) + 1, y1.saturating_sub(y0) + 1);
    let a = GrayImage::from_fn(cw, ch, |x, y| image::Luma([img.get_pixel(x0 + x, y0 + y)[0]]));
    let b = GrayImage::from_fn(cw, ch, |x, y| image::Luma([img.get_pixel(x0 + x, y0 + y)[1]]));
    (a, b)
}

fn script_color(t: &Theme) -> Rgb {
    t.colors.primary
}

fn caps_color(t: &Theme) -> Rgb {
    t.colors.secondary
}

/// A glowing PNG `height` pixels tall plus room for the glow,
/// with its final (width, height).
pub fn png(t: &Theme, height: u32) -> (Vec<u8>, u32, u32) {
    let (a, b) = mask();
    let width = (height as f32 * a.width() as f32 / a.height() as f32).round() as u32;
    let pad = (height / 6).max(2);
    let place = |m: &GrayImage| {
        let small = imageops::resize(m, width, height, imageops::FilterType::Lanczos3);
        let mut big = GrayImage::new(width + pad * 2, height + pad * 2);
        imageops::overlay(&mut big, &small, pad as i64, pad as i64);
        big
    };
    let (a, b) = (place(&a), place(&b));
    let sigma = (height as f32 / 14.0).max(1.0);
    let (ga, gb) = (imageops::blur(&a, sigma), imageops::blur(&b, sigma));
    let (ca, cb) = (script_color(t), caps_color(t));
    let white = Rgb(255, 255, 255);
    let (core_a, core_b) = (ca.mix(white, 0.22), cb.mix(white, 0.22));

    let out = RgbaImage::from_fn(a.width(), a.height(), |x, y| {
        let f = |g: &GrayImage| g.get_pixel(x, y)[0] as f32 / 255.0;
        let (ka, kb, gla, glb) = (f(&a), f(&b), (f(&ga) * 1.6).min(1.0) * 0.8, (f(&gb) * 1.6).min(1.0) * 0.8);
        // Glow first, then the bright core over it (straight-alpha "over").
        let glow_a = gla.max(glb);
        let glow_c = if gla + glb > 0.0 { ca.mix(cb, glb / (gla + glb)) } else { ca };
        let core = ka.max(kb);
        let core_c = if ka + kb > 0.0 { core_a.mix(core_b, kb / (ka + kb)) } else { core_a };
        let alpha = core + glow_a * (1.0 - core);
        if alpha <= 0.0 {
            return Rgba([0, 0, 0, 0]);
        }
        let mixc = |c: u8, g: u8| ((c as f32 * core + g as f32 * glow_a * (1.0 - core)) / alpha).round() as u8;
        Rgba([
            mixc(core_c.0, glow_c.0),
            mixc(core_c.1, glow_c.1),
            mixc(core_c.2, glow_c.2),
            (alpha * 255.0).round() as u8,
        ])
    });
    let (w, h) = out.dimensions();
    let mut buf = std::io::Cursor::new(Vec::new());
    let _ = out.write_to(&mut buf, image::ImageFormat::Png);
    (buf.into_inner(), w, h)
}

/// Hand-drawn pixel version for text-only terminals, where the script face
/// would blur: `a` = "Lyra", `b` = "LINE".
const PIXEL_WORDMARK: [&str; 14] = [
    ".........aaaa........................................................",
    "........aa..aa.......................................................",
    ".......aa...aa.......................................................",
    ".......aa..aa........................................................",
    "......aa..aa.........................................................",
    "......aaaa.....aa....aa..aa.aaa.....aaaa.a...........................",
    ".....aaa.......aa....aa..aaaa..a...aa..aaa..bb.....bb..bb....b..bbbbb",
    ".....aa........aa....aa..aaa......aa....aa..bb.....bb..bbb...b..bb...",
    "....aa........aa....aaa..aa.......aa....aa..bb.....bb..bbbb..b..bb...",
    "....aa........aa...aaa..aa.......aa....aaa..bb.....bb..bb.bb.b..bbbb.",
    ".aaaaaaaaaa....aaaa.aa..aa.......aa...aaaa..bb.....bb..bb..bbb..bb...",
    "aa..aa...aa........aa...aa........aaaa..aa..bbbbb..bb..bb...bb..bbbbb",
    ".aaa.............aaa.................................................",
    "..............aaaa...................................................",
];

/// Columns the pixel wordmark needs.
pub fn pixel_cols() -> usize {
    PIXEL_WORDMARK[0].len() + 1
}

/// The pixel wordmark with a soft drop shadow, as half-block pixels.
pub fn pixels(t: &Theme) -> Pixels {
    let (ca, cb) = (script_color(t), caps_color(t));
    let w = pixel_cols();
    let h = PIXEL_WORDMARK.len() + 1;
    let ink = |x: usize, y: usize| -> Option<char> {
        PIXEL_WORDMARK.get(y).and_then(|r| r.as_bytes().get(x)).map(|b| *b as char).filter(|c| *c != '.')
    };
    let mut px: Pixels = vec![vec![None; w]; h + h % 2];
    for (y, row) in px.iter_mut().enumerate().take(h) {
        for (x, cell) in row.iter_mut().enumerate() {
            // Lighter top half of each letter, like a neon tube catching light.
            let lit = |c: Rgb| if y < 7 { c.mix(Rgb(255, 255, 255), 0.12) } else { c };
            *cell = match ink(x, y) {
                Some('a') => Some(lit(ca)),
                Some(_) => Some(lit(cb)),
                None if x > 0 && y > 0 => match ink(x - 1, y - 1) {
                    Some('a') => Some(ca.darken(0.6)),
                    Some(_) => Some(cb.darken(0.6)),
                    None => None,
                },
                None => None,
            };
        }
    }
    px
}

/// Half-block text lines of the pixel wordmark.
pub fn halfblock(t: &Theme) -> Vec<String> {
    graphics::halfblock(&pixels(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_loads_and_has_both_words() {
        let (a, b) = mask();
        assert!(a.pixels().any(|p| p[0] > 200), "script ink");
        assert!(b.pixels().any(|p| p[0] > 200), "caps ink");
        assert!(a.width() > a.height() * 2);
    }

    #[test]
    fn png_and_halfblock_render() {
        let t = Theme::builtin("miami-vice").unwrap();
        assert_eq!(&png(&t, 80).0[..4], b"\x89PNG");
        let lines = halfblock(&t);
        assert_eq!(lines.len(), (PIXEL_WORDMARK.len() + 2) / 2);
        assert!(PIXEL_WORDMARK.iter().all(|r| r.len() == PIXEL_WORDMARK[0].len()));
    }
}
