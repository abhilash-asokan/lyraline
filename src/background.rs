//! Synthwave wallpaper for terminals that take a background picture:
//! gradient sky, stars, a striped sun, a city skyline, a glowing horizon,
//! a perspective grid floor and two palms. Drawn procedurally in the
//! theme's colours, so every theme gets its own sunset. The sun sits right
//! of centre, leaving the left side (where text lives) calmer.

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

pub fn render(t: &Theme, w: u32, h: u32) -> RgbImage {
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
}
