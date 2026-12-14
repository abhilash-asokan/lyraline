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

pub fn render(t: &Theme, w: u32, h: u32) -> RgbImage {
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

/// Upper-sky stars: sparse, fading towards `limit`.
fn stars(c: Rgb, ix: u32, iy: u32, y: f32, limit: f32) -> Rgb {
    let s = hash(ix / 3, iy / 3);
    if s > 0.9965 && y < limit {
        c.mix(Rgb(255, 255, 255), (0.35 + (s - 0.9965) * 180.0) * (1.0 - y / limit))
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

/// Night city in the rain: three skyline layers, lit windows, vertical neon
/// signs, rain streaks and a wet street that mirrors it all.
fn city(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let street = hf * 0.80;
    let layers = [
        towers(wf, wf * 0.04, wf * 0.08, hf * 0.30, hf * 0.58, 11),
        towers(wf, wf * 0.035, wf * 0.07, hf * 0.18, hf * 0.42, 23),
        towers(wf, wf * 0.05, wf * 0.10, hf * 0.08, hf * 0.26, 37),
    ];
    let shades = [
        p.surface.mix(p.primary, 0.18).darken(0.25),
        p.void.mix(p.surface, 0.55),
        p.void.darken(0.35),
    ];
    let neon = [p.primary, p.secondary, p.accent];
    let scene = |x: f32, y: f32| -> Rgb {
        let mut c = lerp_stops(
            &[(0.0, p.void.darken(0.5)), (0.45, p.void.mix(p.surface, 0.5)), (0.80, p.surface.mix(p.primary, 0.35))],
            y / street,
        );
        for (l, layer) in layers.iter().enumerate() {
            let Some((i, &(tx, bw, bh))) = layer.iter().enumerate().find(|(_, (tx, bw, _))| x >= *tx && x < tx + bw) else {
                continue;
            };
            let top = street - bh;
            if y < top {
                // Neon glow spilling above the roof.
                continue;
            }
            c = shades[l];
            let (u, v) = (x - tx, y - top);
            if l > 0 {
                // Window grid.
                let (cw, ch) = (9.0 * sc, 13.0 * sc);
                let (wx, wy) = ((u / cw) as u32, (v / ch) as u32);
                let inside = (u % cw) > 3.0 * sc && (v % ch) > 5.0 * sc && u > 6.0 * sc && bw - u > 6.0 * sc;
                if inside && hash(wx + i as u32 * 31, wy + l as u32 * 97) > 0.78 {
                    c = p.accent.mix(p.secondary, hash(wx, wy + 5)).darken(0.35 + 0.2 * l as f32);
                }
            }
            // A vertical neon sign on some towers.
            let sign = hash(i as u32, l as u32 + 40);
            if l > 0 && sign > 0.55 {
                let (sx0, sw) = (bw * 0.18, (bw * 0.16).max(8.0 * sc));
                let (sy0, sy1) = (bh * 0.12, bh * 0.55);
                let col = neon[(sign * 30.0) as usize % 3];
                let dx = (u - sx0 - sw / 2.0).abs() - sw / 2.0;
                if v > sy0 && v < sy1 {
                    if dx < 0.0 {
                        let rung = ((v - sy0) / (14.0 * sc)).fract() < 0.7;
                        c = if rung { col.mix(Rgb(255, 255, 255), 0.2) } else { col.darken(0.5) };
                    } else {
                        c = c.mix(col, (1.0 - smooth(0.0, 18.0 * sc, dx)) * 0.45);
                    }
                }
            }
        }
        c
    };
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = if y < street {
            stars(scene(x, y), ix, iy, y, street * 0.35)
        } else {
            // Wet street: a rippled, darkened mirror image.
            let d = y - street;
            let ripple = (y * 0.35 / sc).sin() * 3.0 * sc;
            let m = scene(x + ripple, (street - d * 1.3).max(0.0));
            p.void.darken(0.3).mix(m, 0.55 * (1.0 - smooth(0.0, hf - street, d) * 0.6))
        };
        // Rain: thin slanted streaks.
        let u = x + y * 0.22;
        let colw = 11.0 * sc;
        let col = (u / colw) as u32;
        let seg = ((y + hash(col, 1) * hf) / (hf * 0.09)) as u32;
        if (u / colw).fract() < 0.10 && hash(col, seg + 3) > 0.84 {
            c = c.mix(p.text, 0.16);
        }
        // Street-level haze from the signs.
        c = c.mix(p.primary, (1.0 - smooth(0.0, hf * 0.05, (y - street).abs())) * 0.22);
        px(c)
    })
}

/// Moonlit night with a cherry tree in bloom on the right and petals drifting.
fn sakura(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let blossom = p.hair.unwrap_or(p.primary).mix(p.primary, 0.4);
    let (mx, my, mr) = (wf * 0.64, hf * 0.30, hf * 0.15);
    // Trunk and branches: (from, to, width).
    let limbs = [
        ((0.90, 1.02), (0.86, 0.62), 0.040),
        ((0.86, 0.62), (0.74, 0.42), 0.022),
        ((0.86, 0.62), (0.97, 0.36), 0.022),
        ((0.80, 0.50), (0.78, 0.30), 0.014),
        ((0.74, 0.42), (0.66, 0.40), 0.010),
        ((0.93, 0.45), (1.02, 0.28), 0.012),
    ];
    // Blossom clouds around the branch tips.
    let mut blobs: Vec<(f32, f32, f32)> = Vec::new();
    for (k, &(cx, cy)) in [(0.74, 0.40), (0.97, 0.34), (0.78, 0.28), (0.66, 0.39), (1.01, 0.27), (0.86, 0.36)].iter().enumerate() {
        for j in 0..22u32 {
            let a = hash(j, k as u32 + 70) * 6.283;
            let d = hash(j, k as u32 + 80).sqrt() * 0.10;
            blobs.push((wf * cx + a.cos() * d * hf * 1.3, hf * cy + a.sin() * d * hf * 0.6, hf * (0.018 + hash(j, k as u32 + 90) * 0.026)));
        }
    }
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = lerp_stops(&[(0.0, p.void.darken(0.45)), (0.55, p.surface.darken(0.1)), (1.0, p.primary.mix(p.surface, 0.55))], y / hf);
        c = stars(c, ix, iy, y, hf * 0.6);
        // Moon and halo.
        let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        c = c.mix(p.secondary.mix(p.text, 0.5), (1.0 - smooth(mr, mr * 3.2, d)) * 0.22);
        let moon = p.text.mix(p.accent, 0.08);
        let crater = noise1(x / (mr * 0.35), 5) * noise1(y / (mr * 0.35), 6);
        c = c.mix(moon.darken(crater * 0.18), 1.0 - smooth(mr - 1.5, mr + 1.5, d));
        // Two hill layers.
        let back = hf * (0.72 - 0.07 * ridge(x / (wf * 0.18), 3));
        if y > back {
            c = p.surface.mix(p.primary, 0.12).darken(0.35);
        }
        let front = hf * (0.84 - 0.05 * ridge(x / (wf * 0.12), 8));
        if y > front {
            c = p.void.darken(0.2);
        }
        // Tree.
        for &((ax, ay), (bx, by), wd) in &limbs {
            let (dist, tt) = seg_dist(x, y, wf * ax, hf * ay, wf * bx, hf * by);
            let half = hf * wd * (1.0 - tt * 0.45) / 2.0;
            if dist < half {
                c = p.void.darken(0.4).mix(p.surface, 0.15);
            }
        }
        // Later blobs sit in front; each is lit from the upper left.
        for &(bx, by, r) in &blobs {
            let dd = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
            let cover = 1.0 - smooth(r * 0.9, r, dd);
            if cover > 0.0 {
                let light = (((bx - x) + (by - y)) / (2.0 * r) * 0.5 + 0.5).clamp(0.0, 1.0);
                let bloom = blossom.darken(0.35).mix(blossom.lighten(0.35), light);
                c = c.mix(bloom, cover);
            }
        }
        // Drifting petals.
        let cell = 46.0 * sc;
        let (cx, cy) = ((x / cell) as u32, (y / cell) as u32);
        if hash(cx, cy + 300) > 0.80 {
            let (ox, oy) = (cell * (0.2 + hash(cx, cy + 301) * 0.6), cell * (0.2 + hash(cx, cy + 302) * 0.6));
            let (dx, dy) = (x - (cx as f32 * cell + ox), y - (cy as f32 * cell + oy));
            let a = hash(cx, cy + 303) * 3.14;
            let (rx, ry) = (dx * a.cos() + dy * a.sin(), -dx * a.sin() + dy * a.cos());
            let e = (rx / (5.0 * sc)).powi(2) + (ry / (2.6 * sc)).powi(2);
            if e < 1.0 {
                c = c.mix(blossom.lighten(0.3), 0.9 * (1.0 - e * 0.5));
            }
        }
        px(c)
    })
}

/// Cockpit HUD: hex mesh, targeting reticle with a radar sweep, blips,
/// corner brackets and scanlines.
fn hud(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let (rx, ry, rr) = (wf * 0.68, hf * 0.50, hf * 0.32);
    let sweep = 0.9f32;
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let d = ((x - rx).powi(2) + (y - ry).powi(2)).sqrt();
        let mut c = p.void.darken(0.35).mix(p.surface, (1.0 - smooth(0.0, hf * 0.9, d)) * 0.55);
        // Hex mesh.
        let size = 34.0 * sc;
        let (qx, qy) = (x / (size * 1.732), y / (size * 1.5));
        let row = qy.floor();
        let off = if (row as i32) % 2 == 0 { 0.0 } else { 0.5 };
        let (fx, fy) = ((qx + off).fract() - 0.5, qy.fract() - 0.5);
        let edge = (fx.abs() * 1.732 * size).max((fx.abs() * 0.866 + fy.abs() * 1.5) * size);
        let line = 1.0 - smooth(0.0, 1.4 * sc, (edge - size * 0.82).abs());
        c = c.mix(p.secondary, line * 0.10);
        // Reticle rings with ticks on the outer one.
        for (k, r) in [rr, rr * 0.66, rr * 0.33].iter().enumerate() {
            let ring = 1.0 - smooth(0.0, 1.6 * sc, (d - r).abs());
            c = c.mix(p.secondary, ring * (0.75 - k as f32 * 0.15));
        }
        let ang = (y - ry).atan2(x - rx);
        let tick = ((ang / 6.2832 * 72.0).fract() - 0.5).abs() < 0.08;
        if tick && d > rr && d < rr + 12.0 * sc {
            c = c.mix(p.secondary, 0.8);
        }
        // Crosshair with a gap in the middle.
        let (adx, ady) = ((x - rx).abs(), (y - ry).abs());
        if (adx < 1.2 * sc || ady < 1.2 * sc) && d > rr * 0.12 && d < rr * 1.15 {
            c = c.mix(p.secondary, 0.55);
        }
        // Radar sweep fading behind the beam.
        if d < rr {
            let behind = (sweep - ang).rem_euclid(6.2832);
            c = c.mix(p.secondary, (1.0 - smooth(0.0, 1.1, behind)) * 0.28);
        }
        // Blips.
        let cell = 60.0 * sc;
        let (bx, by) = ((x / cell) as u32, (y / cell) as u32);
        if hash(bx, by + 500) > 0.93 {
            let (cx, cy) = (bx as f32 * cell + cell * 0.5, by as f32 * cell + cell * 0.5);
            let bd = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            if ((cx - rx).powi(2) + (cy - ry).powi(2)).sqrt() < rr * 0.95 {
                c = c.mix(p.accent, (1.0 - smooth(2.0 * sc, 7.0 * sc, bd)) * 0.9);
            }
        }
        // Corner brackets.
        let m = hf * 0.06;
        let (bxx, byy) = ((x - m).min(wf - m - x), (y - m).min(hf - m - y));
        let arm = hf * 0.08;
        let near_x = (x - m).abs() < 2.0 * sc || (wf - m - x).abs() < 2.0 * sc;
        let near_y = (y - m).abs() < 2.0 * sc || (hf - m - y).abs() < 2.0 * sc;
        if (near_x && byy > -2.0 && byy < arm) || (near_y && bxx > -2.0 && bxx < arm) {
            c = c.mix(p.primary, 0.85);
        }
        // Readout bars, bottom right.
        let (bl, bt) = (wf * 0.84, hf * 0.80);
        if x > bl && y > bt && y < bt + hf * 0.1 {
            let bar = ((y - bt) / (9.0 * sc)) as u32;
            let len = (0.3 + hash(bar, 600) * 0.7) * wf * 0.09;
            if ((y - bt) / (9.0 * sc)).fract() < 0.55 && x - bl < len {
                c = c.mix(if bar % 4 == 1 { p.accent } else { p.primary }, 0.6);
            }
        }
        // Scanlines.
        if iy % 3 == 0 {
            c = c.darken(0.12);
        }
        px(c)
    })
}

/// Four-shade handheld landscape: chunky pixels, ordered dithering, a sun,
/// clouds, mountains and rolling hills.
fn pixel(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let shades = [p.void, p.surface, p.primary, p.accent];
    let ps = (h / 160).max(1);
    let (lw, lh) = ((w / ps) as f32, (h / ps) as f32);
    const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    let clouds = [(0.30, 0.18, 0.05), (0.36, 0.16, 0.06), (0.42, 0.19, 0.045), (0.78, 0.30, 0.04), (0.83, 0.28, 0.05)];
    RgbImage::from_fn(w, h, |ix, iy| {
        let (lx, ly) = ((ix / ps) as f32, (iy / ps) as f32);
        let (u, v) = (lx / lw, ly / lh);
        let dither = BAYER[(iy / ps) as usize % 4][(ix / ps) as usize % 4] / 16.0;
        // Sky: lightest at the top, dithering to one shade darker lower down.
        let mut level: f32 = if 1.0 - smooth(0.12, 0.5, v) > dither { 3.0 } else { 2.0 };
        let (sx, sy) = (0.70 * lw, 0.26 * lh);
        let sd = ((lx - sx).powi(2) + (ly - sy).powi(2)).sqrt();
        if sd < lh * 0.09 {
            level = 3.0;
        } else if sd < lh * 0.11 {
            level = 2.0;
        }
        for &(cx, cy, r) in &clouds {
            let dx = (u - cx) * lw / lh;
            if dx * dx + (v - cy).powi(2) * 4.0 < r * r {
                level = 3.0;
            }
        }
        let mountains = 0.64 - 0.34 * ridge(u * 2.6, 41);
        if v > mountains {
            // Snowy ridge line, then shading down into the valley.
            level = if v < mountains + 0.012 { 2.0 } else if smooth(0.0, 0.25, v - mountains) > dither { 0.0 } else { 1.0 };
        }
        let hills = 0.80 - 0.06 * (u * 7.0).sin() * (0.5 + noise1(u * 4.0, 42));
        if v > hills {
            level = if v < hills + 0.012 { 2.0 } else { 0.0 };
        }
        px(shades[(level.floor() as i32).clamp(0, 3) as usize])
    })
}

/// Dusk over a hillside village: a huge low moon, layered mountains, tiled
/// roofs with upturned eaves, a pagoda and glowing paper lanterns.
fn rooftops(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let warm = p.warm.unwrap_or(p.primary);
    let (mx, my, mr) = (wf * 0.66, hf * 0.42, hf * 0.22);
    let houses = towers(wf, wf * 0.07, wf * 0.12, hf * 0.06, hf * 0.15, 61);
    let silhouette = p.void.darken(0.35);
    // Roof profile: 0 at the ridge, 1 at the eave tips, curving up at the ends.
    let roof = |u: f32| -> f32 { let k = (u - 0.5).abs() * 2.0; k.powf(0.7) - (k - 0.85).max(0.0) * 3.0 };
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let sky = lerp_stops(
            &[(0.0, p.void.darken(0.3)), (0.35, p.surface), (0.62, p.primary.mix(p.surface, 0.45)), (0.80, warm.mix(p.accent, 0.3))],
            y / hf,
        );
        let mut c = stars(sky, ix, iy, y, hf * 0.35);
        // Moon.
        let d = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        c = c.mix(p.accent, (1.0 - smooth(mr, mr * 2.4, d)) * 0.25);
        c = c.mix(p.accent.mix(p.text, 0.55), 1.0 - smooth(mr - 1.5, mr + 1.5, d));
        // Mountain layers.
        let far = hf * (0.62 - 0.16 * ridge(x / (wf * 0.22), 51));
        if y > far {
            c = p.surface.mix(p.primary, 0.25).darken(0.15).mix(sky, 0.25);
        }
        let near = hf * (0.72 - 0.10 * ridge(x / (wf * 0.15), 53));
        if y > near {
            c = p.surface.darken(0.45);
        }
        // Village roofs along the bottom.
        let base = hf * 0.86;
        if let Some((i, &(tx, bw, bh))) = houses.iter().enumerate().find(|(_, (tx, bw, _))| x >= *tx && x < tx + bw) {
            let u = (x - tx) / bw;
            let ridge_y = base - bh - hf * 0.05;
            let roof_y = ridge_y + roof(u) * hf * 0.045;
            if y > roof_y {
                c = silhouette;
                // Warm windows under the eaves.
                let (wu, wv) = (u * 5.0, (y - (base - bh * 0.6)) / (hf * 0.016));
                if wv > 0.0 && wv < 1.0 && wu.fract() > 0.4 && wu.fract() < 0.7 && hash(wu as u32 + i as u32 * 7, 77) > 0.6 {
                    c = warm.mix(p.accent, 0.3).darken(0.15);
                }
            }
        }
        // Pagoda on the right: three shrinking tiers.
        let (pcx, pbase) = (wf * 0.87, hf * 0.80);
        for k in 0..3 {
            let k = k as f32;
            let half = hf * (0.12 - k * 0.028);
            let tier_top = pbase - hf * (0.10 + k * 0.10);
            let u = (x - pcx) / half * 0.5 + 0.5;
            if (0.0..=1.0).contains(&u) {
                let eave = tier_top + roof(u) * hf * 0.03;
                let body = (x - pcx).abs() < half * 0.6 && y > tier_top && y < tier_top + hf * 0.10;
                if (y > eave && y < tier_top + hf * 0.035) || body {
                    c = silhouette;
                }
            }
        }
        if (x - pcx).abs() < 2.0 * sc && y > pbase - hf * 0.40 && y < pbase - hf * 0.30 {
            c = silhouette;
        }
        if y > base {
            c = silhouette;
        }
        // Paper lanterns on a string across the left-middle.
        for k in 0..7u32 {
            let lx = wf * (0.30 + k as f32 * 0.06);
            let ly = hf * 0.74 + ((k as f32 * 0.9).sin() * 0.5 + 0.5) * hf * 0.03;
            let (dx, dy) = ((x - lx) / (11.0 * sc), (y - ly) / (14.0 * sc));
            let r = (dx * dx + dy * dy).sqrt();
            c = c.mix(warm, (1.0 - smooth(1.0, 4.5, r)) * 0.35);
            if r < 1.0 {
                c = warm.mix(p.accent, 0.45 * (1.0 - r));
            }
        }
        px(c)
    })
}

/// Misty forest at twilight: layered pine ridges fading into fog, light
/// shafts from the upper right and fireflies.
fn forest(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let mist = p.muted.mix(p.text, 0.35);
    let layers: [(f32, f32, u32); 4] = [(0.50, 0.16, 81), (0.62, 0.15, 83), (0.75, 0.14, 85), (0.90, 0.13, 87)];
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = lerp_stops(&[(0.0, p.void.mix(p.surface, 0.4)), (0.45, p.surface.mix(mist, 0.35)), (0.75, mist.mix(p.accent, 0.12))], y / hf);
        // Light shafts fanning from the upper right.
        let ang = (y + hf * 0.2).atan2(wf * 1.05 - x);
        let shaft = ((ang * 9.0).sin() * 0.5 + 0.5).powi(6) * (1.0 - smooth(0.0, hf * 0.9, y));
        c = c.mix(p.accent.mix(p.text, 0.5), shaft * 0.16);
        for (k, &(base, amp, seed)) in layers.iter().enumerate() {
            // Pine tops: triangles of varying height along a rolling ridge.
            let sp = wf * (0.022 + k as f32 * 0.008);
            let i = (x / sp).floor();
            let u = x / sp - i;
            let tall = 0.4 + hash(i as i32 as u32, seed) * 0.6;
            let peak = (1.0 - (u - 0.5).abs() * 2.0).max(0.0);
            let rolling = hf * (base - 0.06 * ridge(x / (wf * 0.2), seed + 1));
            let top = rolling - hf * amp * tall * peak.powf(0.8);
            if y > top {
                let depth = k as f32 / 3.0;
                c = mist.mix(p.surface, 0.3).mix(p.void.darken(0.3), 0.25 + depth * 0.75);
                // Fog pooling at the foot of each layer.
                c = c.mix(mist, (1.0 - smooth(0.0, hf * 0.07, rolling - y + hf * 0.04)) * 0.3 * (1.0 - depth));
            }
        }
        // Fireflies in the lower half.
        let cell = 52.0 * sc;
        let (cx, cy) = ((x / cell) as u32, (y / cell) as u32);
        if y > hf * 0.45 && hash(cx, cy + 700) > 0.86 {
            let (fx, fy) = (cx as f32 * cell + cell * hash(cx, cy + 701), cy as f32 * cell + cell * hash(cx, cy + 702));
            let fd = ((x - fx).powi(2) + (y - fy).powi(2)).sqrt();
            c = c.mix(p.accent, (1.0 - smooth(1.0 * sc, 9.0 * sc, fd)) * 0.85);
        }
        px(c)
    })
}

/// Magical-girl sky: pastel gradient, four-point sparkles, a crescent moon,
/// a shooting star and puffy clouds along the bottom.
fn starlight(t: &Theme, w: u32, h: u32) -> RgbImage {
    let p = &t.colors;
    let (wf, hf) = (w as f32, h as f32);
    let sc = hf / 800.0;
    let (mx, my, mr) = (wf * 0.74, hf * 0.27, hf * 0.12);
    let sparkle_cols = [p.accent, p.text, p.secondary, p.primary.lighten(0.3)];
    let cloud_col = p.primary.mix(p.text, 0.55);
    RgbImage::from_fn(w, h, |ix, iy| {
        let (x, y) = (ix as f32 + 0.5, iy as f32 + 0.5);
        let mut c = lerp_stops(
            &[(0.0, p.void.mix(p.surface, 0.3)), (0.5, p.surface.mix(p.primary, 0.25)), (0.85, p.primary.mix(p.secondary, 0.35).mix(p.text, 0.25))],
            y / hf,
        );
        c = stars(c, ix, iy, y, hf * 0.7);
        // Crescent moon: a disc with an offset disc cut out.
        let d1 = ((x - mx).powi(2) + (y - my).powi(2)).sqrt();
        let d2 = ((x - mx - mr * 0.45).powi(2) + (y - my + mr * 0.2).powi(2)).sqrt();
        c = c.mix(p.accent, (1.0 - smooth(mr, mr * 2.6, d1)) * 0.18);
        let crescent = (1.0 - smooth(mr - 1.5, mr + 1.5, d1)) * smooth(mr * 0.85 - 1.5, mr * 0.85 + 1.5, d2);
        c = c.mix(p.accent.mix(p.text, 0.4), crescent);
        // Shooting star.
        let (ax, ay, bx, by) = (wf * 0.40, hf * 0.10, wf * 0.58, hf * 0.22);
        let (sd, st) = seg_dist(x, y, ax, ay, bx, by);
        c = c.mix(p.text, (1.0 - smooth(0.0, 2.5 * sc * (0.3 + st), sd)) * st * 0.9);
        // Four-point sparkles.
        let cell = 95.0 * sc;
        let (gx, gy) = ((x / cell) as u32, (y / cell) as u32);
        let r = hash(gx, gy + 900);
        if r > 0.62 && y < hf * 0.8 {
            let (sx, sy) = (gx as f32 * cell + cell * (0.25 + hash(gx, gy + 901) * 0.5), gy as f32 * cell + cell * (0.25 + hash(gx, gy + 902) * 0.5));
            let size = cell * (0.12 + hash(gx, gy + 903) * 0.22);
            let (dx, dy) = ((x - sx).abs(), (y - sy).abs());
            let arm = |a: f32, b: f32| (1.0 - smooth(0.0, size, a)) * (1.0 - smooth(0.0, size * 0.09 * (1.0 - a / size).max(0.05), b));
            let glow = 1.0 - smooth(0.0, size * 0.35, (dx * dx + dy * dy).sqrt());
            let k = arm(dx, dy).max(arm(dy, dx)).max(glow * 0.6);
            c = c.mix(sparkle_cols[(r * 100.0) as usize % 4], k);
        }
        // Clouds: a row of overlapping puffs along the bottom.
        let mut top = hf;
        for k in 0..14u32 {
            let cx = wf * (k as f32 / 13.0);
            let r = hf * (0.08 + hash(k, 950) * 0.07);
            let cy = hf * 0.97 - hash(k, 951) * hf * 0.04;
            let dx = x - cx;
            if dx.abs() < r {
                top = top.min(cy - (r * r - dx * dx).sqrt());
            }
        }
        if y > top {
            c = cloud_col.mix(p.primary.mix(p.surface, 0.4), ((y - top) / (hf * 0.12)).min(1.0) * 0.6);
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
        let img = render(&t, 320, 200);
        assert_eq!(img.dimensions(), (320, 200));
        // Sky darker at the top than at the horizon.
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
            assert_eq!(render(&t, 96, 60).dimensions(), (96, 60));
        }
    }
}
