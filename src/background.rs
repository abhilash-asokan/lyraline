//! Wallpapers for terminals that take a background picture, drawn
//! procedurally in the theme's colours. Each theme picks a scene (`scene` in
//! its TOML; synthwave when unset). Busy parts sit right of centre, leaving
//! the left side (where text lives) calmer.

use crate::color::Rgb;
use crate::config::Theme;
use image::{Rgb as Px, RgbImage};

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cheap deterministic hash for star placement.
fn hash(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

fn lerp_stops(stops: &[(f32, Rgb)], t: f32) -> Rgb {
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if t <= b {
            return ca.mix(cb, ((t - a) / (b - a)).clamp(0.0, 1.0));
        }
    }
    stops.last().map(|s| s.1).unwrap_or(Rgb(0, 0, 0))
}

/// Distance from p to segment ab.
fn seg_dist(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> (f32, f32) {
    let (vx, vy) = (bx - ax, by - ay);
    let t = (((px - ax) * vx + (py - ay) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
    let (dx, dy) = (px - (ax + vx * t), py - (ay + vy * t));
    ((dx * dx + dy * dy).sqrt(), t)
}

struct Palm {
    x: f32,
    base: f32,
    height: f32,
    lean: f32,
}

impl Palm {
    /// Coverage 0..1 of the silhouette at (x, y), all in pixels.
    fn cover(&self, x: f32, y: f32) -> f32 {
        let reach = self.height * 0.5;
        if y > self.base + 2.0 || y < self.base - self.height - reach || (x - self.x - self.lean).abs() > reach + self.lean.abs() {
            return 0.0;
        }
        let top = (self.x + self.lean, self.base - self.height);
        // Trunk: a slightly bowed line, tapering towards the crown.
        let mut best: f32 = 0.0;
        let steps = 12;
        let w0 = self.height * 0.035;
        let mut prev = (self.x, self.base);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let bow = (t * std::f32::consts::PI).sin() * self.lean * 0.35;
            let p = (self.x + self.lean * t - bow, self.base - self.height * t);
            let (d, _) = seg_dist(x, y, prev.0, prev.1, p.0, p.1);
            let w = w0 * (1.0 - 0.45 * t);
            best = best.max(1.0 - smooth(w - 1.0, w + 1.0, d));
            prev = p;
        }
        // Fronds: drooping arcs fanned around the crown.
        let len = self.height * 0.36;
        for k in 0..8 {
            // Fan across the upper half, then let gravity bend each frond.
            let ang = -3.05 + k as f32 * (2.95 / 7.0);
            let mut prev = top;
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let a = ang;
                let droop = t * t * len * 0.95;
                let p = (top.0 + a.cos() * len * t, top.1 + a.sin() * len * t + droop);
                let (d, _) = seg_dist(x, y, prev.0, prev.1, p.0, p.1);
                let w = self.height * 0.03 * (1.0 - t * 0.85) + 0.6;
                best = best.max(1.0 - smooth(w - 0.8, w + 0.8, d));
                prev = p;
            }
        }
        best
    }
}

/// Synthwave: gradient sky, a striped sun, skyline, grid floor and two palms.
fn synthwave(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
    let purple = p.hair2.unwrap_or(p.primary.mix(p.surface, 0.6));
    let night = p.void.darken(0.55);
    let sky = [
        (0.0, night),
        (0.30, p.void.mix(purple, 0.25)),
        (0.50, purple.darken(0.35)),
        (0.62, p.primary.darken(0.3)),
        (0.69, p.primary.mix(warm, 0.55)),
        (0.70, warm.mix(p.accent, 0.4)),
    ];
    let sil = p.void.darken(0.35);
    let sil2 = p.void.mix(purple, 0.25).darken(0.2);
    let (wf, hf) = (w as f32, h as f32);
    let horizon = hf * 0.70;
    let (sx, sy, sr) = (wf * 0.68, hf * 0.50, hf * 0.19);
    let palms = [
        Palm { x: wf * 0.93, base: hf * 0.80, height: hf * 0.50, lean: -wf * 0.02 },
        Palm { x: wf * 0.84, base: hf * 0.74, height: hf * 0.30, lean: wf * 0.015 },
    ];
    // Skyline: rectangles from a fixed seed, kept left and right of the sun.
    let mut towers: Vec<(f32, f32, f32)> = Vec::new();
    let mut x = 0.0;
    let mut i = 0u32;
    while x < wf {
        let bw = wf * (0.025 + hash(i, 7) * 0.04);
        let near_sun = (x + bw / 2.0 - sx).abs() < sr * 1.1;
        let bh = if near_sun { hf * 0.012 } else { hf * (0.02 + hash(i, 3) * 0.07) };
        towers.push((x, bw, bh));
        x += bw;
        i += 1;
    }

    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c;
        if y < horizon {
            c = lerp_stops(&sky, y / hf);
            // Stars in the upper sky.
            let (cx, cy) = (ix / 3, iy / 3);
            let s = hash(cx, cy);
            if s > 0.9965 && y < horizon * 0.6 {
                c = c.mix(Rgb(255, 255, 255), 0.35 + (s - 0.9965) * 180.0);
            }
            // Sun glow and disc with stripes cut into its lower half.
            let d = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
            c = c.mix(p.primary, (1.0 - smooth(sr * 0.8, sr * 2.2, d)) * 0.35);
            let v = (y - (sy - sr)) / (2.0 * sr);
            let disc = 1.0 - smooth(sr - 1.0, sr + 1.0, d);
            let mut cut = 0.0;
            if v > 0.5 {
                let k = (v - 0.5) / 0.5;
                let period = 0.11;
                let ph = (k % period) / period;
                let gap = 0.15 + k * 0.55;
                cut = 1.0 - smooth(gap - 0.04, gap, ph);
            }
            let sun = lerp_stops(&[(0.0, p.accent.mix(Rgb(255, 255, 255), 0.35)), (0.3, p.accent), (0.6, warm), (1.0, p.primary)], v);
            c = c.mix(sun, disc * (1.0 - cut));
            // Skyline silhouette on the horizon.
            let col = towers.iter().find(|(tx, bw, _)| x >= *tx && x < tx + bw);
            if let Some((tx, bw, bh)) = col {
                if y > horizon - bh {
                    c = sil2;
                    let lit = hash((x / 6.0) as u32 + *tx as u32, (y / 8.0) as u32);
                    if lit > 0.93 && (x - tx) > 4.0 && (tx + bw - x) > 4.0 {
                        c = p.primary.mix(warm, 0.3).darken(0.25);
                    }
                }
            }
        } else {
            // Grid floor: lines converge on the sun; rows bunch towards the horizon.
            let depth = (y - horizon) / (hf - horizon); // 0 at horizon, 1 at bottom
            let z = 1.0 / (depth + 0.02);
            let row = (z * 1.6).fract();
            let lane = ((x - sx) / (y - horizon + 1.0) * 1.4).fract().abs();
            let lw_row = 0.06 * (1.0 / (z * 0.08 + 0.4));
            let row_line = 1.0 - smooth(0.0, lw_row.min(0.35), row.min(1.0 - row));
            let lane_line = 1.0 - smooth(0.0, 0.035 * (1.0 + depth), lane.min(1.0 - lane));
            let fade = smooth(0.015, 0.3, depth);
            c = p.void.darken(0.45).mix(purple.darken(0.5), (1.0 - depth) * 0.6);
            let far = smooth(0.03, 0.22, depth);
            c = c.mix(p.secondary, (row_line * far).max(lane_line * far) * fade * 0.85);
            // Horizon reflection of the sun.
            c = c.mix(p.primary, (1.0 - smooth(0.0, 0.18, depth)) * 0.35);
        }
        // Glowing horizon line.
        let hd = (y - horizon).abs();
        c = c.mix(p.primary.mix(Rgb(255, 255, 255), 0.25), (1.0 - smooth(0.0, hf * 0.004, hd)) * 0.9);
        c = c.mix(p.primary, (1.0 - smooth(0.0, hf * 0.03, hd)) * 0.25);
        // Palms in front of everything.
        for (n, palm) in palms.iter().enumerate() {
            let cov = palm.cover(x, y);
            if cov > 0.0 {
                c = c.mix(if n == 0 { sil } else { sil2 }, cov);
            }
        }
        Px([c.0, c.1, c.2])
    })
}

/// The scenes a theme can name with `scene = "…"`.
#[cfg(test)]
pub const SCENES: [&str; 8] = ["synthwave", "city", "sakura", "hud", "pixel", "rooftops", "forest", "starlight"];

/// Painted wallpapers for the built-in themes. Themes without one (made with
/// `theme new`, or user TOML files) get a drawn scene instead.
const PAINTED: &[(&str, &[u8])] = &[
    ("miami-vice", include_bytes!("../assets/wallpapers/miami-vice.jpg")),
    ("tokyo-neon", include_bytes!("../assets/wallpapers/tokyo-neon.jpg")),
    ("sakura-cyber", include_bytes!("../assets/wallpapers/sakura-cyber.jpg")),
    ("mecha-hud", include_bytes!("../assets/wallpapers/mecha-hud.jpg")),
    ("gameboy-pocket", include_bytes!("../assets/wallpapers/gameboy-pocket.jpg")),
    ("shinobi-dusk", include_bytes!("../assets/wallpapers/shinobi-dusk.jpg")),
    ("spirit-forest", include_bytes!("../assets/wallpapers/spirit-forest.jpg")),
    ("magical-starlight", include_bytes!("../assets/wallpapers/magical-starlight.jpg")),
];

/// The painted wallpaper for a built-in theme, at its own size.
fn painted(t: &Theme) -> Option<RgbImage> {
    let bytes = PAINTED.iter().find(|(n, _)| *n == t.name)?.1;
    image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg).ok().map(|i| i.to_rgb8())
}

/// A short fingerprint of the terminal wallpaper for `t`: it changes
/// whenever the picture does, so file names can carry it.
pub fn tag(t: &Theme, w: u32, h: u32) -> u32 {
    let fnv = |b: &[u8]| b.iter().fold(0x811c9dc5u32, |h, &x| (h ^ x as u32).wrapping_mul(0x0100_0193));
    match PAINTED.iter().find(|(n, _)| *n == t.name) {
        Some((_, bytes)) => fnv(bytes),
        None => fnv(&terminal_png(t, w, h)),
    }
}

/// Scale to cover w×h, then crop the middle.
fn cover(img: &RgbImage, w: u32, h: u32) -> RgbImage {
    let (iw, ih) = img.dimensions();
    let k = (w as f32 / iw as f32).max(h as f32 / ih as f32);
    let (sw, sh) = (((iw as f32 * k).ceil() as u32).max(w), ((ih as f32 * k).ceil() as u32).max(h));
    let scaled = image::imageops::resize(img, sw, sh, image::imageops::FilterType::CatmullRom);
    image::imageops::crop_imm(&scaled, (sw - w) / 2, (sh - h) / 2, w, h).to_image()
}

/// PNG for a terminal background: the painted wallpaper at its own size,
/// or a drawn scene at `w`×`h`.
pub fn terminal_png(t: &Theme, w: u32, h: u32) -> Vec<u8> {
    let img = painted(t).unwrap_or_else(|| drawn(t, w, h));
    let mut buf = std::io::Cursor::new(Vec::new());
    let _ = img.write_to(&mut buf, image::ImageFormat::Png);
    buf.into_inner()
}

pub fn render(t: &Theme, w: u32, h: u32) -> RgbImage {
    match painted(t) {
        Some(img) => cover(&img, w, h),
        None => drawn(t, w, h),
    }
}

/// A procedurally drawn scene, for themes without a painted wallpaper.
fn drawn(t: &Theme, w: u32, h: u32) -> RgbImage {
    match t.scene.as_deref().unwrap_or("synthwave") {
        "city" => city(t, w, h),
        "sakura" => sakura(t, w, h),
        "hud" => hud(t, w, h),
        "pixel" => pixel(t, w, h),
        "rooftops" => rooftops(t, w, h),
        "forest" => forest(t, w, h),
        "starlight" => starlight(t, w, h),
        _ => synthwave(t, w, h),
    }
}

/// Smooth 1-D value noise in 0..1.
fn noise1(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let a = hash(i as i32 as u32, seed);
    let b = hash((i as i32 + 1) as u32, seed);
    a + (b - a) * (f * f * (3.0 - 2.0 * f))
}

/// Three octaves of noise1, for ridgelines.
fn ridge(x: f32, seed: u32) -> f32 {
    (noise1(x, seed) * 4.0 + noise1(x * 2.3, seed + 1) * 2.0 + noise1(x * 5.1, seed + 2)) / 7.0
}

fn px(c: Rgb) -> Px<u8> {
    Px([c.0, c.1, c.2])
}

/// Soft halo: 1 at radius r, fading to 0 over `reach`, quadratic falloff.
fn halo(d: f32, r: f32, reach: f32) -> f32 {
    let t = 1.0 - smooth(r, r + reach, d);
    t * t
}

/// Anti-aliased disc coverage.
fn disc(d: f32, r: f32) -> f32 {
    1.0 - smooth(r - 1.2, r + 1.2, d)
}

/// Sparse stars, fading out towards `limit`.
fn stars(c: Rgb, ix: u32, iy: u32, y: f32, limit: f32) -> Rgb {
    let s = hash(ix / 3, iy / 3);
    if s > 0.9965 && y < limit {
        c.mix(Rgb(255, 255, 255), ((0.35 + (s - 0.9965) * 180.0) * (1.0 - y / limit)).min(1.0))
    } else {
        c
    }
}

/// Buildings for one skyline layer: (x, width, height), left to right.
fn towers(wf: f32, min_w: f32, max_w: f32, min_h: f32, max_h: f32, seed: u32) -> Vec<(f32, f32, f32)> {
    let mut out = Vec::new();
    let (mut x, mut i) = (0.0, 0u32);
    while x < wf {
        let bw = min_w + hash(i, seed) * (max_w - min_w);
        // Lower on the left, where the prompt is.
        let lean = 0.55 + 0.45 * (x / wf);
        out.push((x, bw, (min_h + hash(i, seed + 9) * (max_h - min_h)) * lean));
        x += bw;
        i += 1;
    }
    out
}

fn tower_at(layer: &[(f32, f32, f32)], x: f32) -> Option<(usize, f32, f32, f32)> {
    layer.iter().enumerate().find(|(_, (tx, bw, _))| x >= *tx && x < tx + bw).map(|(i, &(a, b, c))| (i, a, b, c))
}

/// Night city by the water: a big moon behind a three-layer skyline, lit
/// windows, neon signs with glow, rim light, and a rippled reflection.
fn city(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let horizon = hf * 0.70;
    let warm = p.warm.unwrap_or(p.accent);
    let glow_c = p.primary.mix(p.secondary, 0.35);
    let sky = [
        (0.0, p.void.darken(0.55)),
        (0.30, p.void.mix(p.primary, 0.22)),
        (0.55, p.surface.mix(p.primary, 0.65)),
        (0.70, p.primary.mix(p.secondary, 0.2).mix(p.text, 0.2)),
    ];
    let (mx, my, mr) = (wf * 0.64, hf * 0.34, hf * 0.15);
    let moon = p.accent.mix(p.text, 0.55);
    let layers = [
        towers(wf, wf * 0.03, wf * 0.06, hf * 0.22, hf * 0.42, 11),
        towers(wf, wf * 0.035, wf * 0.07, hf * 0.12, hf * 0.30, 23),
        towers(wf, wf * 0.05, wf * 0.09, hf * 0.05, hf * 0.17, 37),
    ];
    let neon = [p.primary, p.secondary, warm];
    let above = |x: f32, y: f32| -> Rgb {
        let mut c = lerp_stops(&sky, y / hf);
        let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        c = c.mix(moon, halo(d, mr, hf * 0.45) * 0.45);
        c = c.mix(moon, disc(d, mr));
        let haze = lerp_stops(&sky, horizon / hf);
        for (l, layer) in layers.iter().enumerate() {
            let Some((i, tx, bw, bh)) = tower_at(layer, x) else { continue };
            let top = horizon - bh;
            // Antenna on some towers.
            let mid = tx + bw * 0.5;
            if l < 2 && hash(i as u32, l as u32 + 60) > 0.6 && (x - mid).abs() < 1.2 * sc && y > top - hf * 0.05 && y < top {
                c = p.void.mix(haze, 0.5 - l as f32 * 0.2);
            }
            if y < top {
                continue;
            }
            // Further layers sink into the horizon glow.
            let fog = [0.32, 0.14, 0.0][l];
            c = p.void.darken(0.3 - l as f32 * 0.1).mix(haze, fog);
            let (u, v) = (x - tx, y - top);
            // Rim light on the edge facing the moon.
            let facing = if mid < mx { bw - u } else { u };
            if facing < 2.5 * sc {
                c = c.mix(moon, 0.35 - l as f32 * 0.08);
            }
            if l > 0 {
                let (cw, ch) = (8.0 * sc, 12.0 * sc);
                let (wx, wy) = ((u / cw) as u32, (v / ch) as u32);
                let inside = (u % cw) > 3.5 * sc && (v % ch) > 6.0 * sc && u > 5.0 * sc && bw - u > 5.0 * sc;
                if inside && hash(wx + i as u32 * 31, wy + l as u32 * 97) > 0.8 {
                    c = warm.mix(p.secondary, hash(wx, wy + 5) * 0.6).mix(c, 0.35);
                }
            }
            // A neon sign box on some front towers.
            let s = hash(i as u32, l as u32 + 40);
            if l == 2 && s > 0.5 && i % 2 == 1 {
                let col = neon[(s * 31.0) as usize % 3];
                let (sx0, sx1) = (bw * 0.15, bw * 0.85);
                let (sy0, sy1) = (bh * 0.22, bh * 0.22 + hf * 0.035);
                let dx = (sx0 - u).max(u - sx1).max(0.0);
                let dy = (sy0 - v).max(v - sy1).max(0.0);
                let out = (dx * dx + dy * dy).sqrt();
                let inside = u > sx0 && u < sx1 && v > sy0 && v < sy1;
                let border = inside && (u - sx0 < 2.0 * sc || sx1 - u < 2.0 * sc || v - sy0 < 2.0 * sc || sy1 - v < 2.0 * sc);
                if border {
                    c = col.mix(Rgb(255, 255, 255), 0.35);
                } else if inside {
                    let bar = ((u - sx0) / (7.0 * sc)).fract() < 0.55 && (v - sy0) > 6.0 * sc && sy1 - v > 6.0 * sc;
                    c = if bar { col.mix(c, 0.25) } else { col.darken(0.6) };
                } else {
                    c = c.mix(col, halo(out, 0.0, 16.0 * sc) * 0.5);
                }
            }
        }
        c
    };
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let c = if y < horizon {
            stars(above(x, y), ix, iy, y, horizon * 0.5)
        } else {
            // Water: a rippled, darkened mirror with bright glints.
            let d = y - horizon;
            let ripple = (y * 0.22 / sc).sin() * (1.5 + d * 0.02) * sc;
            let m = above(x + ripple, (horizon - d * 1.15).max(0.0));
            let depth = d / (hf - horizon);
            let mut c = m.mix(p.void.darken(0.4), 0.35 + depth * 0.45);
            let glint = ((y / (3.0 * sc)).floor() as u32, (x / (40.0 * sc)) as u32);
            if hash(glint.1, glint.0) > 0.97 {
                c = c.mix(m.lighten(0.4), 0.5);
            }
            c
        };
        // Horizon glow line, like the synthwave one.
        let hd = (y - horizon).abs();
        let c = c.mix(glow_c.mix(p.text, 0.4), (1.0 - smooth(0.0, 2.0 * sc, hd)) * 0.7);
        px(c.mix(glow_c, halo(hd, 0.0, hf * 0.04) * 0.25))
    })
}

/// Blossoms: (x, y, r), bucketed by column for speed.
struct Blossoms {
    cell: f32,
    cols: Vec<Vec<(f32, f32, f32)>>,
}

impl Blossoms {
    fn new(items: Vec<(f32, f32, f32)>, wf: f32, cell: f32) -> Blossoms {
        let n = (wf / cell) as usize + 2;
        let mut cols = vec![Vec::new(); n];
        for b in items {
            let (a, z) = (((b.0 - b.2) / cell).max(0.0) as usize, ((b.0 + b.2) / cell).max(0.0) as usize);
            for col in cols.iter_mut().take(z.min(n - 1) + 1).skip(a.min(n - 1)) {
                col.push(b);
            }
        }
        Blossoms { cell, cols }
    }
    fn near(&self, x: f32) -> &[(f32, f32, f32)] {
        self.cols.get((x / self.cell).max(0.0) as usize).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

/// Moonlit lake with a snow-capped peak, and a blossoming cherry branch
/// reaching in from the top right; petals drift over the water.
fn sakura(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let horizon = hf * 0.70;
    let pink = p.hair.unwrap_or(p.primary).mix(p.primary, 0.35);
    let sky = [
        (0.0, p.void.darken(0.5)),
        (0.32, p.void.mix(p.surface, 0.8)),
        (0.55, p.surface.mix(p.primary, 0.35)),
        (0.70, p.primary.mix(p.text, 0.35)),
    ];
    let (mx, my, mr) = (wf * 0.60, hf * 0.30, hf * 0.14);
    let moon = p.text.mix(p.primary, 0.06);
    let (fx, fw, fh) = (wf * 0.36, wf * 0.42, hf * 0.30);
    // Branch: tapered segments from the top-right corner.
    let limbs: Vec<((f32, f32), (f32, f32), f32)> = vec![
        ((1.04, -0.04), (0.86, 0.16), 0.030),
        ((0.86, 0.16), (0.72, 0.22), 0.018),
        ((0.72, 0.22), (0.62, 0.20), 0.010),
        ((0.86, 0.16), (0.80, 0.34), 0.014),
        ((0.80, 0.34), (0.83, 0.44), 0.008),
        ((0.95, 0.06), (0.98, 0.26), 0.012),
        ((0.72, 0.22), (0.70, 0.31), 0.008),
    ];
    let mut items = Vec::new();
    for (k, &((ax, ay), (bx, by), _)) in limbs.iter().enumerate() {
        for j in 0..26u32 {
            let tt = hash(j, k as u32 + 70);
            let (cx, cy) = (wf * (ax + (bx - ax) * tt), hf * (ay + (by - ay) * tt));
            let a = hash(j, k as u32 + 80) * 6.283;
            let off = hf * 0.035 * hash(j, k as u32 + 85).sqrt();
            items.push((cx + a.cos() * off, cy + a.sin() * off, hf * (0.010 + hash(j, k as u32 + 90) * 0.010)));
        }
    }
    let blossoms = Blossoms::new(items, wf, hf * 0.05);
    let above = |x: f32, y: f32| -> Rgb {
        let mut c = lerp_stops(&sky, y / hf);
        let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        c = c.mix(p.primary.mix(p.text, 0.5), halo(d, mr, hf * 0.5) * 0.4);
        let crater = noise1(x / (mr * 0.3), 5) * noise1(y / (mr * 0.3), 6);
        c = c.mix(moon.darken(crater * 0.10), disc(d, mr));
        // A lone volcanic peak with a snow cap, lit from the moon side.
        let k = ((x - fx).abs() / fw).min(1.0);
        let peak = horizon - fh * (1.0 - k).powf(1.5) * (1.0 + 0.04 * noise1(x / (wf * 0.02), 9));
        if y > peak {
            // Moonlit right face, shadowed left; the change is gradual.
            let lit = smooth(fx - fw * 0.15, fx + fw * 0.25, x);
            let haze = lerp_stops(&sky, horizon / hf);
            c = p.surface.darken(0.3).mix(haze, 0.3 + lit * 0.2);
            // Snow above a ragged altitude line, thinning into streaks.
            let snow_line = horizon - fh * (0.58 + 0.06 * noise1(x / (wf * 0.014), 4) + 0.05 * noise1(x / (wf * 0.005), 7));
            if y < snow_line {
                c = p.text.mix(p.secondary, 0.12).mix(haze, 0.15).darken(0.28 * (1.0 - lit));
            }
        }
        let shore = horizon - hf * 0.03 * ridge(x / (wf * 0.1), 12);
        if y > shore {
            c = p.void.darken(0.25);
        }
        c
    };
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = if y < horizon {
            stars(above(x, y), ix, iy, y, horizon * 0.6)
        } else {
            let d = y - horizon;
            let ripple = (y * 0.7 / sc).sin() * (1.5 + d * 0.02) * sc;
            let m = above(x + ripple, (horizon - d * 1.1).max(0.0));
            let mut c = m.mix(p.void.darken(0.35), 0.3 + d / (hf - horizon) * 0.4);
            // Moonlight path on the water.
            let lane = halo((x - mx).abs(), 0.0, mr * 0.9);
            if hash((x / (30.0 * sc)) as u32, (y / (2.5 * sc)) as u32) > 0.55 {
                c = c.mix(moon, lane * 0.55);
            }
            c
        };
        c = c.mix(p.primary.mix(p.text, 0.4), (1.0 - smooth(0.0, 1.5 * sc, (y - horizon).abs())) * 0.4);
        // Branch and blossoms.
        for &((ax, ay), (bx, by), wd) in &limbs {
            let (dist, tt) = seg_dist(x, y, wf * ax, hf * ay, wf * bx, hf * by);
            let half = hf * wd * (1.0 - tt * 0.5) / 2.0;
            if dist < half + 1.0 {
                c = c.mix(p.void.darken(0.5), 1.0 - smooth(half - 1.0, half + 1.0, dist));
            }
        }
        for &(bx, by, r) in blossoms.near(x) {
            let dd = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
            if dd < r * 2.2 {
                c = c.mix(pink, halo(dd, r, r * 1.2) * 0.25);
            }
            let cov = disc(dd, r);
            if cov > 0.0 {
                // Five soft petals: brighter at the rim lobes, a darker heart.
                let a = (y - by).atan2(x - bx) + bx;
                let lobe = ((a * 2.5).cos() * 0.5 + 0.5) * (dd / r);
                let lit = ((bx - x) + (by - y)) / (2.0 * r) * 0.5 + 0.5;
                let col = pink.darken(0.25).mix(pink.lighten(0.45), (lit * 0.7 + lobe * 0.3).clamp(0.0, 1.0));
                let col = if dd < r * 0.25 { p.accent.mix(pink, 0.4) } else { col };
                c = c.mix(col, cov);
            }
        }
        // A few large drifting petals with a soft glow.
        let cell = 90.0 * sc;
        let (cx, cy) = ((x / cell) as u32, (y / cell) as u32);
        if hash(cx, cy + 300) > 0.72 && x > wf * 0.3 {
            let (ox, oy) = (cell * (0.2 + hash(cx, cy + 301) * 0.6), cell * (0.2 + hash(cx, cy + 302) * 0.6));
            let (dx, dy) = (x - (cx as f32 * cell + ox), y - (cy as f32 * cell + oy));
            let a = hash(cx, cy + 303) * 3.14;
            let (rx, ry) = (dx * a.cos() + dy * a.sin(), -dx * a.sin() + dy * a.cos());
            let e = (rx / (7.0 * sc)).powi(2) + (ry / (3.6 * sc)).powi(2);
            c = c.mix(pink.lighten(0.3), (1.0 - smooth(0.7, 1.0, e)) * 0.95);
        }
        px(c)
    })
}

/// Orbit cockpit: a planet's glowing limb below, a star flaring on the
/// horizon, and a crisp HUD (reticle, pitch ladder, brackets, readouts).
fn hud(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let (pcx, pcy, pr) = (wf * 0.55, hf * 2.35, hf * 1.72);
    let (sx, sy) = (wf * 0.80, hf * 0.62);
    let line = p.secondary;
    let (rx, ry, rr) = (wf * 0.66, hf * 0.40, hf * 0.20);
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = lerp_stops(&[(0.0, p.void.darken(0.6)), (0.6, p.void.mix(p.surface, 0.6)), (0.75, p.surface.mix(p.primary, 0.3))], y / hf);
        c = stars(c, ix, iy, y, hf * 0.75);
        // Planet with banded clouds and an atmosphere rim.
        let d = ((x - pcx).powi(2) + (y - pcy).powi(2)).sqrt();
        c = c.mix(line.mix(p.primary, 0.3), halo(d, pr, hf * 0.12) * 0.55);
        if d < pr {
            let band = noise1((y - (pcy - pr)) / (hf * 0.018) + noise1(x / (wf * 0.08), 3) * 3.0, 7);
            let ground = p.surface.mix(p.primary, 0.25).mix(p.void, 0.35).mix(p.secondary.darken(0.4), band * 0.35);
            let shade = smooth(0.0, wf * 0.7, (x - sx).abs() + (y - sy).abs() * 2.0);
            c = ground.darken(shade * 0.6);
            c = c.mix(line.mix(Rgb(255, 255, 255), 0.3), (1.0 - smooth(0.0, hf * 0.012, pr - d)) * 0.85);
        }
        // Star flare on the limb.
        let sd = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
        c = c.mix(p.accent.mix(Rgb(255, 255, 255), 0.5), halo(sd, 0.0, hf * 0.18) * 0.6);
        let streak = halo((y - sy).abs(), 0.0, 2.5 * sc) * halo((x - sx).abs(), 0.0, wf * 0.25);
        c = c.mix(Rgb(255, 255, 255), streak * 0.8 + disc(sd, hf * 0.012));
        // Reticle.
        let rd = ((x - rx).powi(2) + (y - ry).powi(2)).sqrt();
        let ring = |r: f32, wd: f32| 1.0 - smooth(0.0, wd * sc, (rd - r).abs());
        let ang = (y - ry).atan2(x - rx);
        let gap = ((ang * 4.0 / 3.14159).fract() - 0.5).abs() > 0.12;
        let mut hudc = ring(rr, 1.5) * if gap { 1.0 } else { 0.0 } + ring(rr * 0.55, 1.2) * 0.7 + disc(rd, 3.0 * sc);
        let tick = ((ang / 6.2832 * 48.0).fract() - 0.5).abs() < 0.07 && rd > rr + 4.0 * sc && rd < rr + 12.0 * sc;
        if tick {
            hudc += 0.7;
        }
        let (adx, ady) = ((x - rx).abs(), (y - ry).abs());
        if (ady < 1.0 * sc && adx > rr * 0.62 && adx < rr * 0.9) || (adx < 1.0 * sc && ady > rr * 0.62 && ady < rr * 0.9) {
            hudc += 0.9;
        }
        // Pitch ladder either side of the reticle.
        for k in [-2.0f32, -1.0, 1.0, 2.0] {
            let ly = ry + k * hf * 0.09;
            if (y - ly).abs() < 1.0 * sc && adx > rr * 1.25 && adx < rr * 1.6 {
                hudc += 0.6;
            }
        }
        c = c.mix(line, hudc.min(1.0) * 0.85);
        // Corner brackets.
        let m = hf * 0.06;
        let arm = hf * 0.07;
        let (bx, by) = ((x - m).min(wf - m - x), (y - m).min(hf - m - y));
        let nx = (x - m).abs() < 1.5 * sc || (wf - m - x).abs() < 1.5 * sc;
        let ny = (y - m).abs() < 1.5 * sc || (hf - m - y).abs() < 1.5 * sc;
        if (nx && by > -1.5 && by < arm) || (ny && bx > -1.5 && bx < arm) {
            c = c.mix(p.primary, 0.9);
        }
        // Readouts, bottom right.
        let (bl, bt) = (wf * 0.82, hf * 0.12);
        if x > bl && y > bt && y < bt + hf * 0.09 {
            let row = ((y - bt) / (10.0 * sc)) as u32;
            let len = (0.3 + hash(row, 600) * 0.7) * wf * 0.1;
            if ((y - bt) / (10.0 * sc)).fract() < 0.4 && x - bl < len {
                c = c.mix(if row == 2 { p.accent } else { line }, 0.75);
            }
        }
        if iy % 3 == 0 {
            c = c.darken(0.06);
        }
        px(c)
    })
}

/// Handheld pixel art: a striped sun over a lake, mountains with snow,
/// a row of pines and clouds, in exactly four shades.
fn pixel(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let shades = [p.void, p.surface, p.primary, p.accent];
    let ps = (h / 135).max(1);
    let (lw, lh) = ((w / ps) as f32, (h / ps) as f32);
    let clouds = [(0.18, 0.20, 0.06), (0.24, 0.17, 0.07), (0.31, 0.21, 0.05), (0.52, 0.12, 0.04), (0.57, 0.10, 0.05)];
    RgbImage::from_fn(w, h, |ix, iy| {
        let (lx, ly) = ((ix / ps) as f32 + 0.5, (iy / ps) as f32 + 0.5);
        let (u, v) = (lx / lw, ly / lh);
        let checker = ((ix / ps) + (iy / ps)) % 2 == 0;
        let horizon = 0.64;
        let scene = |u: f32, v: f32, refl: bool| -> usize {
            // Sky in bands: light, a checker band, then mid.
            let mut s = if v < 0.30 { 3 } else if v < 0.36 { if checker { 3 } else { 2 } } else { 2 };
            let (sx, sy, sr) = (0.70, 0.42, 0.15);
            let dx = (u - sx) * lw / lh;
            let dd = (dx * dx + (v - sy).powi(2)).sqrt();
            if dd < sr {
                let stripe = v > sy && ((v - sy) / 0.028).fract() < 0.18 + (v - sy) * 4.0;
                s = if stripe { 2 } else { 3 };
            } else if dd < sr + 0.012 && !refl {
                s = 3;
            }
            for &(cx, cy, r) in &clouds {
                let ddx = (u - cx) * lw / lh;
                let e = ddx * ddx + ((v - cy) * 1.7).powi(2);
                if e < r * r {
                    s = if v > cy + r * 0.40 { 2 } else { 3 };
                }
            }
            let m = horizon - 0.30 * ridge(u * 2.4, 41).powf(1.4);
            if v > m {
                let snow = v < m + 0.03 && m < horizon - 0.20;
                s = if snow { 3 } else if v < m + 0.006 { 2 } else { 1 };
            }
            // Pines along the shore.
            let tw = 0.022;
            let i = (u / tw).floor();
            let tu = u / tw - i;
            let th = 0.05 + hash(i as i32 as u32, 9) * 0.05;
            let tier = ((horizon - v) / th * 3.0).fract();
            let half = (1.0 - (horizon - v) / th) * 0.5 * (0.6 + tier * 0.4);
            if v < horizon && v > horizon - th && (tu - 0.5).abs() < half {
                s = 0;
            }
            s
        };
        let s = if v < horizon {
            scene(u, v, false)
        } else if v > 0.86 {
            // Grassy foreground.
            let tuft = (u * 60.0).sin() * 0.008;
            if v < 0.865 + tuft { 1 } else { 0 }
        } else {
            // Lake: dark water, a few ripple dashes, and the sun's path.
            let row = (v * lh) as u32;
            let dash = |w: f32| ((u * lw) / w) as u32;
            let path = ((u - 0.70) * lw / lh).abs() < 0.13 - (v - horizon) * 0.2;
            if path && row % 3 != 0 {
                if hash(dash(5.0), row) > 0.25 { 3 } else { 2 }
            } else if row % 4 == 0 && hash(dash(9.0), row + 50) > 0.7 {
                2
            } else {
                1
            }
        };
        px(shades[s])
    })
}

/// Dusk over a hillside village: a huge rising moon, mountain layers in
/// haze, curved roofs with rim light and warm windows, a five-tier pagoda,
/// lanterns on a string and birds.
fn rooftops(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let warm = p.warm.unwrap_or(p.primary);
    let sky = [
        (0.0, p.void.darken(0.4)),
        (0.28, p.surface.mix(p.void, 0.3)),
        (0.48, p.surface.mix(p.primary, 0.35)),
        (0.63, p.primary.mix(warm, 0.4)),
        (0.74, p.accent.mix(warm, 0.35)),
    ];
    let (mx, my, mr) = (wf * 0.64, hf * 0.47, hf * 0.21);
    let moon = p.accent.mix(p.text, 0.6);
    let houses = towers(wf, wf * 0.06, wf * 0.11, hf * 0.04, hf * 0.11, 61);
    let dark = p.void.darken(0.4);
    let roof = |u: f32| -> f32 {
        let k = (u - 0.5).abs() * 2.0;
        k.powf(0.65) - (k - 0.82).max(0.0) * 4.0
    };
    let base = hf * 0.88;
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let skyc = lerp_stops(&sky, y / hf);
        let mut c = stars(skyc, ix, iy, y, hf * 0.32);
        let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        c = c.mix(p.accent, halo(d, mr, hf * 0.55) * 0.35);
        let crater = noise1(x / (mr * 0.25), 15) * noise1(y / (mr * 0.25), 16);
        c = c.mix(moon.darken(crater * 0.12), disc(d, mr));
        // Birds crossing the moon.
        for k in 0..4u32 {
            let (bx, by) = (mx - mr * (0.2 + k as f32 * 0.28), my - mr * (0.3 - hash(k, 5) * 0.5));
            let s = (8.0 + hash(k, 6) * 5.0) * sc;
            let dx = (x - bx) / s;
            if dx.abs() < 1.0 {
                let wing = by - s * 0.45 * (1.0 - (dx.abs() - 0.5).abs() * 2.0).max(0.0) + s * 0.25 * dx.abs();
                if (y - wing).abs() < 1.3 * sc {
                    c = dark;
                }
            }
        }
        // Mountain layers, each a step further from the haze.
        let haze = lerp_stops(&sky, 0.70);
        let ranges = [(0.60, 0.20, 51, 0.65), (0.70, 0.14, 53, 0.40), (0.78, 0.09, 55, 0.18)];
        for (k, &(b, a, seed, fog)) in ranges.iter().enumerate() {
            let top = hf * (b - a * ridge(x / (wf * (0.25 - k as f32 * 0.05)), seed));
            if y > top {
                c = p.void.mix(p.surface, 0.4).mix(haze, fog);
                // Mist pooling at the foot.
                c = c.mix(haze.lighten(0.1), halo(hf * b - y, 0.0, hf * 0.05) * 0.35);
            }
        }
        // Village roofs.
        if let Some((i, tx, bw, bh)) = tower_at(&houses, x) {
            let u = (x - tx) / bw;
            let ridge_y = base - bh - hf * 0.045;
            let roof_y = ridge_y + roof(u) * hf * 0.04;
            if y > roof_y {
                c = dark;
                if y - roof_y < 2.0 * sc {
                    c = dark.mix(warm, 0.55);
                }
                let (wu, wv) = (u * 5.0, (y - (base - bh * 0.55)) / (hf * 0.018));
                if (0.0..1.0).contains(&wv) && wu.fract() > 0.38 && wu.fract() < 0.68 && hash(wu as u32 + i as u32 * 7, 77) > 0.55 {
                    c = warm.mix(p.accent, 0.5);
                }
            }
        }
        // Five-tier pagoda.
        let (pcx, pbase) = (wf * 0.86, hf * 0.86);
        for k in 0..5 {
            let k = k as f32;
            let half = hf * (0.10 - k * 0.014);
            let tier_y = pbase - hf * (0.06 + k * 0.07);
            let u = (x - pcx) / half * 0.5 + 0.5;
            if (0.0..=1.0).contains(&u) {
                let eave = tier_y + roof(u) * hf * 0.028;
                let body = (x - pcx).abs() < half * 0.55 && y > tier_y && y < tier_y + hf * 0.07;
                if (y > eave && y < tier_y + hf * 0.03) || body {
                    c = dark;
                    if (y - eave).abs() < 1.6 * sc && y < tier_y + hf * 0.03 {
                        c = dark.mix(warm, 0.6);
                    }
                }
            }
        }
        if (x - pcx).abs() < 1.8 * sc && y > pbase - hf * 0.50 && y < pbase - hf * 0.36 {
            c = dark;
        }
        if y > base {
            c = dark;
        }
        // Lanterns on a sagging string.
        let (l0, l1) = (wf * 0.32, wf * 0.74);
        if x > l0 && x < l1 {
            let tt = (x - l0) / (l1 - l0);
            let sy = hf * 0.70 + (tt * 3.14159).sin() * hf * 0.05;
            if (y - sy).abs() < 0.9 * sc {
                c = dark;
            }
        }
        for k in 0..9u32 {
            let tt = (k as f32 + 0.5) / 9.0;
            let lx = l0 + (l1 - l0) * tt;
            let ly = hf * 0.70 + (tt * 3.14159).sin() * hf * 0.05 + 16.0 * sc;
            let (dx, dy) = ((x - lx) / (10.0 * sc), (y - ly) / (13.0 * sc));
            let r = (dx * dx + dy * dy).sqrt();
            c = c.mix(warm, halo(r, 1.0, 4.0) * 0.45);
            if r < 1.0 {
                let ribs = ((dy * 3.0).fract() < 0.15) as i32 as f32;
                c = warm.mix(p.accent, 0.55 * (1.0 - r)).darken(ribs * 0.25);
            }
        }
        px(c)
    })
}

/// Sunrise in a misty pine forest: a glowing sun low in the trees, god rays,
/// five ridges of pines fading into fog, and fireflies.
fn forest(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let warm = p.warm.unwrap_or(p.accent);
    let sky = [
        (0.0, p.void.mix(p.surface, 0.5)),
        (0.30, p.surface.mix(p.secondary, 0.35)),
        (0.52, p.secondary.mix(p.accent, 0.35).mix(p.text, 0.2)),
        (0.62, p.accent.mix(p.text, 0.45)),
    ];
    let (sx, sy) = (wf * 0.66, hf * 0.50);
    let sun = p.accent.mix(Rgb(255, 255, 255), 0.6);
    let layers: [(f32, f32, u32, f32); 5] = [(0.52, 0.10, 81, 0.80), (0.60, 0.12, 83, 0.62), (0.69, 0.14, 85, 0.42), (0.79, 0.16, 87, 0.20), (0.92, 0.20, 89, 0.0)];
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = lerp_stops(&sky, y / hf);
        let d = ((x - sx).powi(2) + (y - sy).powi(2)).sqrt();
        c = c.mix(sun, halo(d, hf * 0.05, hf * 0.5) * 0.6);
        c = c.mix(sun, disc(d, hf * 0.06));
        let fogc = lerp_stops(&sky, 0.58).mix(sun, 0.15);
        for (k, &(b, a, seed, fog)) in layers.iter().enumerate() {
            // Pines: tiered triangles of varying height on a rolling base.
            let sp = wf * (0.018 + k as f32 * 0.009);
            let i = (x / sp).floor();
            let u = x / sp - i + (hash(i as i32 as u32, seed + 3) - 0.5) * 0.3;
            let tall = 0.5 + hash(i as i32 as u32, seed) * 0.5;
            let rolling = hf * (b - 0.05 * ridge(x / (wf * 0.22), seed + 1));
            let th = hf * a * tall;
            let rel = ((rolling - y) / th).clamp(0.0, 1.0);
            let tier = (rel * 4.0).fract();
            let half = (1.0 - rel) * 0.5 * (0.75 + 0.25 * (1.0 - tier));
            if y > rolling || ((u - 0.5).abs() < half && y > rolling - th) {
                c = p.void.mix(p.surface, 0.35).mix(fogc, fog);
                // Sun-side rim on the nearer trees.
                if k >= 2 && (u - 0.5).abs() > half - 0.06 && (u > 0.5) == (x < sx) && y < rolling {
                    c = c.mix(sun, 0.25 * (1.0 - fog));
                }
            }
            // Fog band at the foot of each ridge.
            if k < 4 {
                c = c.mix(fogc, halo((y - rolling).abs(), 0.0, hf * 0.035) * 0.35);
            }
        }
        // God rays from the sun.
        let ang = (y - sy).atan2(x - sx);
        let ray = ((ang * 11.0 + noise1(ang * 6.0, 3) * 2.0).sin() * 0.5 + 0.5).powi(4);
        c = c.mix(sun, ray * halo(d, 0.0, hf * 0.9) * 0.22);
        // Fireflies over the darker lower half.
        let cell = 60.0 * sc;
        let (cx, cy) = ((x / cell) as u32, (y / cell) as u32);
        if y > hf * 0.62 && hash(cx, cy + 700) > 0.82 {
            let (fx, fy) = (cx as f32 * cell + cell * hash(cx, cy + 701), cy as f32 * cell + cell * hash(cx, cy + 702));
            let fd = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
            c = c.mix(warm.mix(p.accent, 0.6), halo(fd, 1.5 * sc, 10.0 * sc) * 0.8);
            c = c.mix(Rgb(255, 255, 230), disc(fd, 1.8 * sc));
        }
        px(c)
    })
}

/// Magical-girl night: a glowing crescent, sparkles, a shooting star, a
/// fairy-tale castle on a far cloud bank and lit puffy clouds in front.
fn starlight(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let warm = p.warm.unwrap_or(p.accent);
    let sky = [
        (0.0, p.void.darken(0.3)),
        (0.30, p.surface.mix(p.hair2.unwrap_or(p.primary), 0.35)),
        (0.58, p.primary.mix(p.surface, 0.35)),
        (0.78, warm.mix(p.primary, 0.45).mix(p.text, 0.2)),
    ];
    let (mx, my, mr) = (wf * 0.72, hf * 0.26, hf * 0.12);
    let moon = p.accent.mix(p.text, 0.45);
    let sparkle_cols = [p.accent, p.text, p.secondary, p.text];
    let puffs = |seed: u32, base: f32, n: u32, rmin: f32, rmax: f32, x: f32| -> f32 {
        let mut top = f32::MAX;
        for k in 0..n {
            let cx = wf * ((k as f32 + hash(k, seed) * 0.6) / (n as f32 - 1.0));
            let r = hf * (rmin + hash(k, seed + 1) * (rmax - rmin));
            let cy = hf * base - hash(k, seed + 2) * hf * 0.03 + r * 0.85;
            let dx = x - cx;
            if dx.abs() < r {
                top = top.min(cy - (r * r - dx * dx).sqrt());
            }
        }
        top
    };
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = stars(lerp_stops(&sky, y / hf), ix, iy, y, hf * 0.65);
        // Crescent with a wide glow.
        let d1 = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        let d2 = ((x - mx - mr * 0.42).powi(2) + (y - my + mr * 0.22).powi(2)).sqrt();
        c = c.mix(p.primary.mix(p.accent, 0.5), halo(d1, mr, hf * 0.4) * 0.35);
        c = c.mix(moon, disc(d1, mr) * (1.0 - disc(d2, mr * 0.86)));
        // Shooting star with a glowing tail.
        let (ax, ay, bx, by) = (wf * 0.30, hf * 0.08, wf * 0.50, hf * 0.20);
        let (sd, st) = seg_dist(x, y, ax, ay, bx, by);
        c = c.mix(p.secondary.mix(p.text, 0.5), halo(sd, 0.0, 6.0 * sc * (0.2 + st)) * st * 0.7);
        c = c.mix(Rgb(255, 255, 255), disc(sd, 1.4 * sc * (0.3 + st)) * st);
        c = c.mix(Rgb(255, 255, 255), halo(((x - bx).powi(2) + (y - by).powi(2)).sqrt(), 0.0, 14.0 * sc));
        // Sparkles: four-point stars with a soft core.
        let cell = 130.0 * sc;
        let (gx, gy) = ((x / cell) as u32, (y / cell) as u32);
        let r = hash(gx, gy + 900);
        if r > 0.55 && y < hf * 0.72 {
            let (sx, sy) = (gx as f32 * cell + cell * (0.2 + hash(gx, gy + 901) * 0.6), gy as f32 * cell + cell * (0.2 + hash(gx, gy + 902) * 0.6));
            let size = cell * (0.08 + hash(gx, gy + 903).powi(2) * 0.30);
            let (dx, dy) = ((x - sx).abs(), (y - sy).abs());
            let arm = |a: f32, b: f32| (1.0 - smooth(0.0, size, a)) * (1.0 - smooth(0.0, 1.2 * sc + size * 0.05 * (1.0 - a / size).max(0.0), b));
            let core = halo((dx * dx + dy * dy).sqrt(), 0.0, size * 0.4);
            let k = arm(dx, dy).max(arm(dy, dx)).max(core * 0.8);
            c = c.mix(sparkle_cols[(r * 100.0) as usize % 4], k);
        }
        // Far cloud bank with a castle.
        let far = puffs(960, 0.70, 24, 0.05, 0.08, x);
        let (kx, kbase) = (wf * 0.40, hf * 0.66);
        let spires = [(-0.050, 0.10, 0.012), (-0.022, 0.16, 0.016), (0.0, 0.22, 0.020), (0.024, 0.15, 0.015), (0.052, 0.11, 0.012)];
        let castle_c = p.surface.mix(p.void, 0.3).mix(lerp_stops(&sky, 0.62), 0.25);
        for &(ox, tall, half) in &spires {
            let cx = kx + ox * wf;
            let top = kbase - tall * hf;
            let cone = top - hf * 0.05;
            let in_tower = (x - cx).abs() < half * wf && y > top && y < kbase;
            let in_cone = y > cone && y <= top && (x - cx).abs() < half * wf * 1.3 * (y - cone) / (top - cone);
            if in_tower || in_cone {
                c = castle_c;
                let row = ((y - top) / (hf * 0.045)) as u32;
                if in_tower && (x - cx).abs() < half * wf * 0.22 && ((y - top) / (hf * 0.045)).fract() < 0.35 && hash(row, (ox * 1000.0) as i32 as u32) > 0.5 {
                    c = warm.mix(p.accent, 0.5);
                }
            }
        }
        if (x - kx).abs() < wf * 0.06 && y > kbase - hf * 0.05 && y < kbase {
            c = castle_c;
        }
        if y > far {
            let k = ((y - far) / (hf * 0.06)).min(1.0);
            c = p.primary.mix(p.text, 0.35).mix(p.primary.mix(p.surface, 0.3), k);
        }
        // Near clouds: lit tops, shaded bellies.
        let near = puffs(970, 0.86, 16, 0.07, 0.11, x);
        if y > near {
            let k = ((y - near) / (hf * 0.10)).min(1.0);
            c = p.text.mix(p.primary, 0.25).mix(p.primary.mix(p.hair2.unwrap_or(p.surface), 0.45), k);
            if y - near < 2.0 * sc {
                c = c.mix(Rgb(255, 255, 255), 0.6);
            }
        }
        px(c)
    })
}

/// PNG bytes of the wallpaper.
pub fn png(t: &Theme, w: u32, h: u32) -> Vec<u8> {
    let mut buf = std::io::Cursor::new(Vec::new());
    let _ = render(t, w, h).write_to(&mut buf, image::ImageFormat::Png);
    buf.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_a_png() {
        let t = Theme::builtin("miami-vice").unwrap();
        let img = drawn(&t, 320, 200);
        assert_eq!(img.dimensions(), (320, 200));
        // Drawn synthwave: sky darker at the top than at the horizon.
        let top = img.get_pixel(20, 2);
        let hz = img.get_pixel(20, 138);
        assert!(top.0.iter().map(|v| *v as u32).sum::<u32>() < hz.0.iter().map(|v| *v as u32).sum::<u32>());
        assert_eq!(&png(&t, 64, 40)[..4], b"\x89PNG");
    }

    #[test]
    fn every_builtin_has_a_known_scene() {
        for name in crate::config::builtin_names() {
            let t = Theme::builtin(name).unwrap();
            let scene = t.scene.as_deref().unwrap_or("synthwave");
            assert!(SCENES.contains(&scene), "{name}: unknown scene {scene}");
            assert!(painted(&t).is_some(), "{name}: no painted wallpaper");
            assert_eq!(render(&t, 96, 60).dimensions(), (96, 60));
            assert_eq!(drawn(&t, 96, 60).dimensions(), (96, 60));
        }
    }
}
