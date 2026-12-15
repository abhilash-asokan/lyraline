//! Kiko's frost blade: the artwork. Everything is drawn as smooth vector
//! shapes in world units (see sim.rs) and scaled to whatever pixel size the
//! terminal can show, from a 120-cell half-block grid to full resolution.

use super::sim::{Game, Kind, Obj, Phase, GY, H, HZ, KS, PX, SLASH_TIME};
use std::f32::consts::{PI, TAU};
use tiny_skia::{
    Color, FillRule, GradientStop, LineCap, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap, Point,
    RadialGradient, Rect, Shader, SpreadMode, Stroke, Transform,
};

type C3 = [f32; 3];

// Palette slots.
const TOP: usize = 0;
const BOT: usize = 1;
const GLOW: usize = 2;
const SUN: usize = 3;
const FUJI: usize = 4;
const FUJI_S: usize = 5;
const SNOW: usize = 6;
const SNOW_S: usize = 7;
const RANGE: usize = 8;
const LAKE: usize = 9;
const LAKE2: usize = 10;
const TREE: usize = 11;
const BLOS: usize = 12;
const BLOS2: usize = 13;
const BLO_L: usize = 14;
const GROUND: usize = 15;
const GROUND_S: usize = 16;
const ICE: usize = 17;

/// Icy morning, pink twilight, aurora night.
const PALS: [[u32; 18]; 3] = [
    [
        0x86c9f0, 0xeef9ff, 0xffe0ee, 0xfffaf0, 0x7f9fcc, 0x5d7db0, 0xffffff, 0xcfe1f4, 0xb4d0ec, 0xa9d8f2, 0xe2f4ff,
        0x5a3a4c, 0xffb3cd, 0xff86b0, 0xffe0ec, 0xf6fbff, 0xbcd7ee, 0x9fd6f5,
    ],
    [
        0x3d3f8a, 0xf7b8d0, 0xffc6a6, 0xffe6c8, 0x5b5d9e, 0x43457f, 0xf8e8f4, 0xc6b8de, 0x8c8cc2, 0x9c92c8, 0xf0c4dc,
        0x3c2638, 0xf59ac0, 0xde6c9c, 0xffd0e2, 0xece4f6, 0xab9eca, 0xc6b6ea,
    ],
    [
        0x040b22, 0x1c3a6c, 0x46e0b8, 0xf2f6ff, 0x213866, 0x152649, 0xcfe0f8, 0x8299c6, 0x1a2c58, 0x16305c, 0x2c5288,
        0x1d1626, 0xd488b4, 0xb0628e, 0xf0c0dc, 0xc0d2ee, 0x7088ba, 0x7fb6ee,
    ],
];

const RED: C3 = [232.0, 62.0, 84.0];
const RED2: C3 = [170.0, 34.0, 58.0];
const NAVY: C3 = [44.0, 56.0, 104.0];
const NAVY_L: C3 = [92.0, 112.0, 176.0];
const NAVY_D: C3 = [26.0, 32.0, 66.0];
const SKIN: C3 = [255.0, 228.0, 210.0];
const INK: C3 = [24.0, 20.0, 34.0];
const WHITE: C3 = [255.0, 255.0, 255.0];
const GOLD: C3 = [255.0, 210.0, 90.0];

fn hex(u: u32) -> C3 {
    [((u >> 16) & 255) as f32, ((u >> 8) & 255) as f32, (u & 255) as f32]
}

fn mix(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn rgb(c: [u8; 3]) -> C3 {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}

/// How much of morning, twilight and night to show at this distance.
pub fn sky_weights(cam: f32) -> [f32; 3] {
    let p = (cam / 20.0 % 2400.0) / 800.0;
    let i = p.floor() as usize % 3;
    let f = p - p.floor();
    let t = ((f - 0.8) / 0.2).clamp(0.0, 1.0);
    let e = t * t * (3.0 - 2.0 * t);
    let mut w = [0.0; 3];
    w[i] += 1.0 - e;
    w[(i + 1) % 3] += e;
    w
}

fn rot(deg_rad: f32) -> Transform {
    Transform::from_rotate(deg_rad.to_degrees())
}

fn oval(x: f32, y: f32, rx: f32, ry: f32) -> Option<Path> {
    Rect::from_xywh(x - rx, y - ry, rx * 2.0, ry * 2.0).map(PathBuilder::from_oval).flatten()
}

fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    let n = (((a1 - a0).abs() * r / 2.0).ceil() as usize).clamp(2, 64);
    for i in 0..=n {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        let (x, y) = (cx + a.cos() * r, cy + a.sin() * r);
        if i == 0 {
            pb.move_to(x, y)
        } else {
            pb.line_to(x, y)
        }
    }
    pb.finish()
}

fn line(x0: f32, y0: f32, x1: f32, y1: f32) -> Option<Path> {
    let mut pb = PathBuilder::new();
    pb.move_to(x0, y0);
    pb.line_to(x1, y1);
    pb.finish()
}

/// Seeded numbers for the fixed scenery.
fn seeded(mut s: u64) -> impl FnMut() -> f32 {
    move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 40) as f32 / (1u64 << 24) as f32
    }
}

pub struct Art {
    pub pm: Pixmap,
    /// Visible width in world units.
    pub vw: f32,
    base: Transform,
    ts: Transform,
    alpha: f32,
    white: bool,
    mask: Option<Mask>,
    pal: [C3; 18],
    wt: [f32; 3],
    t: f32,
    cam: f32,
    stars: Vec<[f32; 4]>,
    trees: Vec<Vec<[f32; 4]>>,
}

#[derive(Clone, Copy)]
enum Scenery {
    Tree(usize, f32),
    Torii,
    Lanterns,
}

const SCENE: [(Scenery, f32); 8] = [
    (Scenery::Tree(0, 1.0), 30.0),
    (Scenery::Torii, 150.0),
    (Scenery::Tree(1, 1.25), 250.0),
    (Scenery::Lanterns, 345.0),
    (Scenery::Tree(2, 0.9), 420.0),
    (Scenery::Tree(3, 1.1), 560.0),
    (Scenery::Torii, 660.0),
    (Scenery::Tree(1, 1.0), 760.0),
];
const SCENE_LEN: f32 = 860.0;
/// The sky above this line is cropped off: it's empty, and the game is short.
pub const TOP_Y: f32 = 6.0;
const STAR_SPAN: f32 = 2400.0;

impl Art {
    /// A `w` × `h` pixel canvas. It always shows the course from TOP_Y down
    /// to the bottom; a wider canvas shows more of it sideways.
    pub fn new(w: u32, h: u32) -> Option<Art> {
        let (w, h) = (w.max(32), h.max(12));
        let pm = Pixmap::new(w, h)?;
        let k = h as f32 / (H - TOP_Y);
        let vw = w as f32 / k;
        let mut r = seeded(29);
        let stars = (0..140).map(|_| [r() * STAR_SPAN, r() * 90.0, r() * 6.0, 0.4 + r() * 0.9]).collect();
        let trees = (0..4)
            .map(|i| {
                let mut r = seeded(101 + i * 17);
                (0..22).map(|_| [r() - 0.5, r() - 0.5, r(), r()]).collect()
            })
            .collect();
        let base = Transform::from_scale(k, k).pre_translate(0.0, -TOP_Y);
        Some(Art {
            pm,
            vw,
            base,
            ts: base,
            alpha: 1.0,
            white: false,
            mask: None,
            pal: PALS[0].map(hex),
            wt: [1.0, 0.0, 0.0],
            t: 0.0,
            cam: 0.0,
            stars,
            trees,
        })
    }

    pub fn width(&self) -> u32 {
        self.pm.width()
    }
    pub fn height(&self) -> u32 {
        self.pm.height()
    }

    // ---------- painting primitives ----------

    fn color(&self, c: C3, a: f32) -> Color {
        let c = if self.white { WHITE } else { c };
        Color::from_rgba((c[0] / 255.0).clamp(0.0, 1.0), (c[1] / 255.0).clamp(0.0, 1.0), (c[2] / 255.0).clamp(0.0, 1.0), (a * self.alpha).clamp(0.0, 1.0))
            .unwrap_or(Color::BLACK)
    }

    fn solid(&self, c: C3, a: f32) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color(self.color(c, a));
        p.anti_alias = true;
        p
    }

    fn linear(&self, x0: f32, y0: f32, x1: f32, y1: f32, stops: &[(f32, C3, f32)]) -> Paint<'static> {
        let gs = stops.iter().map(|&(p, c, a)| GradientStop::new(p, self.color(c, a))).collect();
        let mut p = Paint::default();
        p.anti_alias = true;
        p.shader = LinearGradient::new(Point::from_xy(x0, y0), Point::from_xy(x1, y1), gs, SpreadMode::Pad, Transform::identity())
            .unwrap_or(Shader::SolidColor(self.color(stops[0].1, stops[0].2)));
        p
    }

    fn radial(&self, x: f32, y: f32, r: f32, stops: &[(f32, C3, f32)]) -> Paint<'static> {
        let gs = stops.iter().map(|&(p, c, a)| GradientStop::new(p, self.color(c, a))).collect();
        let mut p = Paint::default();
        p.anti_alias = true;
        p.shader = RadialGradient::new(Point::from_xy(x, y), Point::from_xy(x, y), r, gs, SpreadMode::Pad, Transform::identity())
            .unwrap_or(Shader::SolidColor(self.color(stops[0].1, stops[0].2)));
        p
    }

    fn fill(&mut self, path: Option<Path>, paint: &Paint) {
        if let Some(path) = path {
            self.pm.fill_path(&path, paint, FillRule::Winding, self.ts, self.mask.as_ref());
        }
    }

    fn stroke(&mut self, path: Option<Path>, paint: &Paint, width: f32) {
        if let Some(path) = path {
            let s = Stroke { width, line_cap: LineCap::Round, ..Stroke::default() };
            self.pm.stroke_path(&path, paint, &s, self.ts, self.mask.as_ref());
        }
    }

    fn circle(&mut self, x: f32, y: f32, r: f32, c: C3, a: f32) {
        let p = self.solid(c, a);
        self.fill(PathBuilder::from_circle(x, y, r.max(0.05)), &p);
    }

    fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32, angle: f32, c: C3, a: f32) {
        let p = self.solid(c, a);
        let saved = self.ts;
        self.ts = saved.pre_translate(x, y).pre_concat(rot(angle));
        self.fill(oval(0.0, 0.0, rx, ry), &p);
        self.ts = saved;
    }

    fn rr(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: C3, a: f32) {
        let p = self.solid(c, a);
        self.fill(round_rect(x, y, w, h, r), &p);
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, paint: &Paint) {
        self.fill(Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect), paint);
    }

    fn glow(&mut self, x: f32, y: f32, r: f32, c: C3, a: f32) {
        if a <= 0.004 {
            return;
        }
        let p = self.radial(x, y, r, &[(0.0, c, a), (0.45, c, a * 0.35), (1.0, c, 0.0)]);
        self.rect(x - r, y - r, r * 2.0, r * 2.0, &p);
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: C3, a: f32, w: f32) {
        let p = self.solid(c, a);
        self.stroke(line(x0, y0, x1, y1), &p, w);
    }

    fn mask_of(&self, path: Option<Path>, ts: Transform) -> Option<Mask> {
        let mut m = Mask::new(self.pm.width(), self.pm.height())?;
        m.fill_path(&path?, FillRule::Winding, true, ts);
        Some(m)
    }

    // ---------- scenery ----------

    fn fuji_path(fx: f32, base: f32) -> Option<Path> {
        let mut pb = PathBuilder::new();
        pb.move_to(fx - 210.0, base);
        pb.cubic_to(fx - 120.0, base - 30.0, fx - 60.0, 48.0, fx - 20.0, 30.0);
        pb.line_to(fx + 20.0, 30.0);
        pb.cubic_to(fx + 60.0, 48.0, fx + 120.0, base - 30.0, fx + 210.0, base);
        pb.close();
        pb.finish()
    }

    fn fuji(&mut self, fx: f32) {
        let pal = self.pal;
        let body = self.linear(0.0, 30.0, 0.0, HZ, &[(0.0, pal[FUJI], 1.0), (1.0, mix(pal[FUJI], pal[RANGE], 0.5), 1.0)]);
        self.fill(Self::fuji_path(fx, HZ), &body);
        let saved = self.mask.take();
        self.mask = self.mask_of(Self::fuji_path(fx, HZ), self.ts);
        // Snow cap with drips.
        let mut pb = PathBuilder::new();
        pb.move_to(fx - 21.0, 30.0);
        pb.cubic_to(fx - 40.0, 44.0, fx - 54.0, 56.0, fx - 66.0, 66.0);
        for (dx, dy) in [(-58.0, 74.0), (-50.0, 66.0), (-40.0, 80.0), (-30.0, 68.0), (-20.0, 84.0), (-10.0, 70.0), (0.0, 88.0), (10.0, 71.0), (20.0, 82.0), (30.0, 68.0), (42.0, 78.0), (52.0, 66.0), (62.0, 72.0), (66.0, 66.0)] {
            pb.line_to(fx + dx, dy - 2.0);
        }
        pb.cubic_to(fx + 54.0, 56.0, fx + 40.0, 44.0, fx + 21.0, 30.0);
        pb.close();
        let snow = self.linear(fx - 60.0, 0.0, fx + 60.0, 0.0, &[(0.0, pal[SNOW], 1.0), (1.0, mix(pal[SNOW], pal[SNOW_S], 0.4), 1.0)]);
        self.fill(pb.finish(), &snow);
        // The side away from the light.
        let mut pb = PathBuilder::new();
        pb.move_to(fx + 2.0, 28.0);
        pb.cubic_to(fx + 14.0, 60.0, fx + 6.0, 90.0, fx + 16.0, HZ);
        pb.line_to(fx + 230.0, HZ);
        pb.line_to(fx + 230.0, 20.0);
        pb.close();
        let shade = self.solid(pal[FUJI_S], 0.38);
        self.fill(pb.finish(), &shade);
        let ridge = self.solid(pal[SNOW_S], 0.6);
        for dx in [-30.0f32, -8.0, 14.0, 36.0] {
            let mut pb = PathBuilder::new();
            pb.move_to(fx + dx * 0.4, 34.0);
            pb.quad_to(fx + dx * 0.8, 55.0, fx + dx, 72.0);
            self.stroke(pb.finish(), &ridge, 1.0);
        }
        self.mask = saved;
    }

    fn tree(&mut self, x: f32, base: f32, sc: f32, id: usize) {
        let pal = self.pal;
        let bark = self.solid(pal[TREE], 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x, base);
        pb.cubic_to(x + 2.0 * sc, base - 14.0 * sc, x - 4.0 * sc, base - 24.0 * sc, x + 2.0 * sc, base - 36.0 * sc);
        self.stroke(pb.finish(), &bark, 6.0 * sc);
        let mut pb = PathBuilder::new();
        pb.move_to(x, base - 24.0 * sc);
        pb.quad_to(x - 12.0 * sc, base - 30.0 * sc, x - 20.0 * sc, base - 36.0 * sc);
        pb.move_to(x + sc, base - 30.0 * sc);
        pb.quad_to(x + 14.0 * sc, base - 34.0 * sc, x + 22.0 * sc, base - 40.0 * sc);
        self.stroke(pb.finish(), &bark, 3.0 * sc);
        let cl = self.trees[id].clone();
        for &[a, b, r, _] in &cl {
            self.circle(x + a * 52.0 * sc, base - 44.0 * sc + b * 24.0 * sc, (6.0 + r * 6.0) * sc, pal[BLOS2], 1.0);
        }
        for &[a, b, r, _] in &cl {
            self.circle(x + a * 52.0 * sc - 1.5 * sc, base - 45.5 * sc + b * 24.0 * sc, (5.0 + r * 5.0) * sc, pal[BLOS], 1.0);
        }
        for &[a, b, r, s] in &cl {
            if s > 0.55 {
                self.circle(x + a * 52.0 * sc - 3.0 * sc, base - 47.0 * sc + b * 24.0 * sc, (2.0 + r * 2.0) * sc, pal[BLO_L], 1.0);
            }
        }
        // Snow resting on top of the blossom.
        for &[a, b, r, s] in &cl {
            if b < -0.15 && s > 0.3 {
                let (cx, cy) = (x + a * 52.0 * sc, base - 49.0 * sc + b * 24.0 * sc - (4.0 + r * 4.0) * sc);
                let (rx, ry) = ((4.0 + r * 4.0) * sc, (1.6 + r) * sc);
                let mut pb = PathBuilder::new();
                pb.move_to(cx - rx, cy);
                pb.quad_to(cx, cy - ry * 2.0, cx + rx, cy);
                pb.close();
                let p = self.solid(pal[SNOW], 0.95);
                self.fill(pb.finish(), &p);
            }
        }
    }

    fn torii(&mut self, x: f32, base: f32) {
        let pal = self.pal;
        let red = mix([214.0, 58.0, 58.0], pal[TREE], self.wt[2] * 0.5);
        let sh = mix(red, [0.0; 3], 0.25);
        self.rr(x + 4.0, base - 38.0, 5.0, 38.0, 1.0, red, 1.0);
        self.rr(x + 33.0, base - 38.0, 5.0, 38.0, 1.0, red, 1.0);
        self.rr(x, base - 31.0, 42.0, 3.5, 1.0, red, 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x - 6.0, base - 44.0);
        pb.quad_to(x + 21.0, base - 38.0, x + 48.0, base - 44.0);
        pb.line_to(x + 47.0, base - 39.0);
        pb.quad_to(x + 21.0, base - 35.0, x - 5.0, base - 39.0);
        pb.close();
        let p = self.solid(sh, 1.0);
        self.fill(pb.finish(), &p);
        let mut pb = PathBuilder::new();
        pb.move_to(x - 6.0, base - 46.0);
        pb.quad_to(x + 21.0, base - 41.0, x + 48.0, base - 46.0);
        let p = self.solid(pal[SNOW], 1.0);
        self.stroke(pb.finish(), &p, 3.0);
        self.rr(x + 19.0, base - 38.0, 4.0, 7.0, 1.0, sh, 1.0);
    }

    fn lanterns(&mut self, x: f32, base: f32) {
        let pal = self.pal;
        let rope = self.solid(pal[TREE], 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x, base);
        pb.line_to(x, base - 40.0);
        pb.move_to(x + 60.0, base);
        pb.line_to(x + 60.0, base - 40.0);
        pb.move_to(x, base - 40.0);
        pb.quad_to(x + 30.0, base - 30.0, x + 60.0, base - 40.0);
        self.stroke(pb.finish(), &rope, 2.0);
        let lit = self.wt[1] * 0.7 + self.wt[2];
        for i in [0.25f32, 0.5, 0.75] {
            let lx = x + 60.0 * i;
            let ly = base - 40.0 + (i * PI).sin() * 10.0 + 4.0 + (self.t * 2.0 + i * 9.0).sin();
            self.glow(lx, ly + 4.0, 16.0, [255.0, 170.0, 110.0], 0.5 * lit);
            self.rr(lx - 4.0, ly, 8.0, 10.0, 4.0, mix([226.0, 64.0, 70.0], [255.0, 150.0, 100.0], lit * 0.6), 1.0);
            self.rr(lx - 2.0, ly - 1.0, 4.0, 1.5, 0.5, pal[TREE], 1.0);
            self.rr(lx - 2.0, ly + 9.5, 4.0, 1.5, 0.5, pal[TREE], 1.0);
        }
    }

    fn aurora(&mut self, a: f32) {
        if a < 0.03 {
            return;
        }
        for k in 0..3 {
            let kf = k as f32;
            let band = if k == 1 { [140.0, 120.0, 255.0] } else { [80.0, 240.0, 190.0] };
            let p = self.linear(0.0, 10.0 + kf * 10.0, 0.0, 90.0 + kf * 8.0, &[(0.0, band, 0.0), (0.35, band, 0.55 * a * 0.6), (1.0, band, 0.0)]);
            let mut pb = PathBuilder::new();
            let mut x = 0.0;
            while x <= self.vw + 16.0 {
                let y = 18.0 + kf * 12.0 + (x * 0.012 + self.t * 0.35 + kf * 2.0).sin() * 14.0 + (x * 0.031 - self.t * 0.2).sin() * 6.0;
                if x == 0.0 {
                    pb.move_to(x, y)
                } else {
                    pb.line_to(x, y)
                }
                x += 8.0;
            }
            let mut x = self.vw;
            while x >= 0.0 {
                pb.line_to(x, 70.0 + kf * 10.0 + (x * 0.012 + self.t * 0.35 + kf * 2.0).sin() * 14.0);
                x -= 8.0;
            }
            pb.close();
            self.fill(pb.finish(), &p);
        }
    }

    /// Where the sun (or moon) hangs: right of centre, lower at twilight.
    fn sun_pos(&self) -> (f32, f32) {
        (self.vw * 0.72, 26.0 + self.wt[1] * 30.0)
    }

    /// The height of a ridge line at screen x.
    fn ridge_y(x: f32, off: f32, base: f32, amp: f32, f: f32) -> f32 {
        let wx = x + off;
        base - (wx * f).sin().abs() * amp - (wx * f * 3.1).sin() * amp * 0.22 - (wx * f * 7.3).sin() * amp * 0.06
    }

    fn ridge(&mut self, off: f32, base: f32, amp: f32, f: f32, c: C3, a: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(0.0, HZ + 1.0);
        let mut x = 0.0f32;
        while x <= self.vw + 16.0 {
            pb.line_to(x, Self::ridge_y(x, off, base, amp, f));
            x += 4.0;
        }
        pb.line_to(self.vw + 16.0, HZ + 1.0);
        pb.close();
        let p = self.solid(c, a);
        self.fill(pb.finish(), &p);
    }

    /// Soft cloud banks drifting high up, thinner at night.
    fn clouds(&mut self) {
        let pal = self.pal;
        let a = 0.7 - self.wt[2] * 0.45;
        let lit = mix(WHITE, pal[GLOW], 0.35);
        let shade = mix(pal[BOT], pal[TOP], 0.3);
        let span = self.vw + 260.0;
        for i in 0..((self.vw / 160.0) as usize + 3) {
            let seed = i as f32 * 12.9898;
            let x = (i as f32 * 173.0 - self.cam * 0.02 - self.t * 4.0).rem_euclid(span) - 130.0;
            let y = 30.0 + (seed.sin() * 43758.5).fract().abs() * 34.0;
            let w = 30.0 + (seed.cos() * 9631.7).fract().abs() * 40.0;
            self.ell(x, y + 3.0, w, 6.0, 0.0, shade, a * 0.35);
            self.ell(x, y, w * 0.9, 5.0, 0.0, lit, a * 0.8);
            self.ell(x - w * 0.35, y - 3.5, w * 0.38, 6.0, 0.0, lit, a * 0.9);
            self.ell(x + w * 0.2, y - 4.5, w * 0.3, 7.0, 0.0, lit, a);
        }
    }

    fn hills(&mut self) {
        let pal = self.pal;
        let off = self.cam * 0.07;
        let (base, amp, f) = (HZ - 3.0, 13.0, 0.017);
        let c = mix(pal[RANGE], pal[TREE], 0.45);
        self.ridge(off, base, amp, f, c, 1.0);
        let pine = mix(c, pal[TREE], 0.5);
        let pal_p = self.solid(pine, 1.0);
        // Pines stand on fixed spots of the hills, so they scroll with them.
        let step = 9.0;
        let first = ((off / step).floor() - 1.0) as i64;
        for n in first..first + (self.vw / step) as i64 + 4 {
            let h = ((n as f32 * 78.233).sin() * 43758.5).fract().abs();
            if h < 0.45 {
                continue;
            }
            let x = n as f32 * step - off;
            let y = Self::ridge_y(x, off, base, amp, f) + 2.0;
            let ph = 6.0 + h * 7.0;
            let mut pb = PathBuilder::new();
            pb.move_to(x, y - ph);
            pb.line_to(x + ph * 0.38, y);
            pb.line_to(x - ph * 0.38, y);
            pb.close();
            self.fill(pb.finish(), &pal_p);
        }
        // A five-roofed pagoda every 1100 units along the far shore.
        let px = 700.0 - off.rem_euclid(1100.0);
        for x in [px, px + 1100.0] {
            if (-30.0..self.vw + 30.0).contains(&x) {
                self.pagoda(x, Self::ridge_y(x, off, base, amp, f) + 3.0, pine);
            }
        }
    }

    fn pagoda(&mut self, x: f32, y: f32, c: C3) {
        let p = self.solid(c, 1.0);
        let mut by = y;
        for i in 0..5 {
            let w = 13.0 - i as f32 * 2.0;
            self.rect(x - w * 0.35, by - 5.0, w * 0.7, 5.0, &p);
            let mut pb = PathBuilder::new();
            pb.move_to(x - w * 0.75, by - 4.0);
            pb.quad_to(x - w * 0.4, by - 5.0, x - w * 0.3, by - 7.0);
            pb.line_to(x + w * 0.3, by - 7.0);
            pb.quad_to(x + w * 0.4, by - 5.0, x + w * 0.75, by - 4.0);
            pb.close();
            self.fill(pb.finish(), &p);
            by -= 6.5;
        }
        self.line(x, by, x, by - 6.0, c, 1.0, 0.9);
    }

    fn world(&mut self) {
        let pal = self.pal;
        let (wt, t, cam) = (self.wt, self.t, self.cam);
        let sky = self.linear(0.0, 0.0, 0.0, HZ, &[(0.0, pal[TOP], 1.0), (0.75, pal[BOT], 1.0), (1.0, mix(pal[BOT], pal[GLOW], 0.5), 1.0)]);
        self.rect(0.0, 0.0, self.vw, HZ + 1.0, &sky);
        let sa = wt[2] + wt[1] * 0.4;
        if sa > 0.02 {
            for s in self.stars.clone() {
                let x = (s[0] - cam * 0.01).rem_euclid(STAR_SPAN);
                if x > self.vw {
                    continue;
                }
                self.circle(x, s[1], s[3] * 0.6, WHITE, sa * (0.5 + 0.5 * (t * 2.0 + s[2]).sin()));
            }
        }
        self.aurora(wt[2]);
        let (sx, sy) = self.sun_pos();
        self.glow(sx, sy, 60.0, pal[GLOW], 0.35);
        self.glow(sx, sy, 24.0, pal[SUN], 0.6);
        if wt[2] > 0.5 {
            // Crescent: the disc minus an offset disc.
            let mut pb = PathBuilder::new();
            pb.push_circle(sx, sy, 11.0);
            pb.push_circle(sx + 5.0, sy - 3.0, 9.5);
            let saved = self.mask.take();
            self.mask = self.mask_of(PathBuilder::from_circle(sx, sy, 11.0), self.ts);
            if let Some(path) = pb.finish() {
                let p = self.solid(pal[SUN], 1.0);
                self.pm.fill_path(&path, &p, FillRule::EvenOdd, self.ts, self.mask.as_ref());
            }
            self.mask = saved;
        } else {
            self.circle(sx, sy, 11.0, pal[SUN], 1.0);
        }
        self.clouds();
        // Far ranges, pale with distance.
        let far = mix(pal[RANGE], pal[BOT], 0.5);
        self.ridge(cam * 0.012, HZ - 26.0, 30.0, 0.011, far, 1.0);
        // Fuji drifts so slowly it stays in view for minutes at a time.
        let fx = (self.vw * 0.32 + 210.0 - cam * 0.004).rem_euclid(self.vw + 420.0) - 210.0;
        self.fuji(fx);
        // Mist pooling along the horizon.
        let mist = self.linear(0.0, HZ - 34.0, 0.0, HZ, &[(0.0, pal[BOT], 0.0), (1.0, mix(pal[BOT], pal[GLOW], 0.4), 0.75)]);
        self.rect(0.0, HZ - 34.0, self.vw, 34.0, &mist);
        // Near hills on the far shore: pines, and a pagoda now and then.
        self.hills();
        // Frozen lake, with Fuji upside down in it.
        let lake = self.linear(0.0, HZ, 0.0, 146.0, &[(0.0, pal[LAKE2], 1.0), (1.0, pal[LAKE], 1.0)]);
        self.rect(0.0, HZ, self.vw, 30.0, &lake);
        let (saved_mask, saved_ts) = (self.mask.take(), self.ts);
        self.mask = self.mask_of(Rect::from_xywh(0.0, HZ, self.vw, 28.0).map(PathBuilder::from_rect), self.ts);
        self.ts = saved_ts.pre_translate(0.0, HZ * 2.0).pre_scale(1.0, -1.0);
        self.alpha = 0.32;
        self.fuji(fx);
        self.alpha = 1.0;
        self.ts = saved_ts;
        self.mask = saved_mask;
        // The sun or moon's path across the ice.
        let (sx, _) = self.sun_pos();
        for i in 0..8 {
            let y = HZ + 2.0 + i as f32 * 3.2;
            let w = 5.0 + i as f32 * 2.2 + (t * 2.5 + i as f32).sin() * 2.0;
            self.line(sx - w, y, sx + w, y, pal[SUN], 0.5 - i as f32 * 0.05, 1.1);
        }
        for i in 0..9 {
            let y = HZ + 4.0 + i as f32 * 2.7;
            let x = (i as f32 * 97.0 - cam * 0.15).rem_euclid(self.vw);
            self.line(x, y, x + 18.0 + i as f32 * 3.0, y, WHITE, 0.45, 0.8);
        }
        // Shore.
        let shore = self.linear(0.0, 144.0, 0.0, 158.0, &[(0.0, pal[SNOW], 1.0), (1.0, pal[GROUND_S], 1.0)]);
        let mut pb = PathBuilder::new();
        pb.move_to(0.0, 148.0);
        let mut x = 0.0f32;
        while x <= self.vw + 16.0 {
            pb.line_to(x, 146.0 + ((x + cam * 0.45) * 0.05).sin() * 1.5);
            x += 10.0;
        }
        pb.line_to(self.vw, GY + 6.0);
        pb.line_to(0.0, GY + 6.0);
        pb.close();
        self.fill(pb.finish(), &shore);
        let off = (cam * 0.45) % SCENE_LEN;
        let tiles = (self.vw / SCENE_LEN).ceil() as i32 + 1;
        for k in (0..tiles).map(|k| k as f32) {
            for (s, dx) in SCENE {
                let x = dx + k * SCENE_LEN - off;
                if !(-80.0..=self.vw + 80.0).contains(&x) {
                    continue;
                }
                match s {
                    Scenery::Tree(id, sc) => self.tree(x, 151.0, sc, id),
                    Scenery::Torii => self.torii(x, 151.0),
                    Scenery::Lanterns => self.lanterns(x, 151.0),
                }
            }
        }
        // The snowy path Kiko runs on.
        let ground = self.linear(0.0, GY - 8.0, 0.0, H, &[(0.0, pal[GROUND], 1.0), (0.25, mix(pal[GROUND], pal[GROUND_S], 0.35), 1.0), (1.0, pal[GROUND_S], 1.0)]);
        let mut pb = PathBuilder::new();
        pb.move_to(0.0, GY - 4.0);
        let mut x = 0.0f32;
        while x <= self.vw + 16.0 {
            pb.line_to(x, GY - 4.0 + ((x + cam) * 0.04).sin() * 1.2);
            x += 8.0;
        }
        pb.line_to(self.vw, H);
        pb.line_to(0.0, H);
        pb.close();
        self.fill(pb.finish(), &ground);
        let ice = self.solid(pal[ICE], 0.5);
        for i in 0..7 {
            let x = (i as f32 * 83.0 - cam).rem_euclid(self.vw + 60.0) - 30.0;
            let y = GY + 8.0 + ((i * 13) % 26) as f32;
            let mut pb = PathBuilder::new();
            pb.move_to(x, y);
            pb.quad_to(x + 14.0, y - 2.0, x + 30.0, y + 1.0);
            self.stroke(pb.finish(), &ice, 1.0);
        }
        for i in 0..14 {
            let x = (i as f32 * 41.0 - cam).rem_euclid(self.vw);
            let y = GY + 3.0 + ((i * 29) % 30) as f32;
            let a = (t * 3.0 + i as f32 * 1.7).sin().max(0.0);
            if a > 0.6 {
                self.line(x, y - 2.5, x, y + 2.5, WHITE, a, 1.2);
                self.line(x - 2.5, y, x + 2.5, y, WHITE, a, 0.8);
            }
        }
        for i in 0..10 {
            let x = (i as f32 * 57.0 - cam).rem_euclid(self.vw);
            let y = GY + 6.0 + ((i * 17) % 28) as f32;
            self.ell(x, y, 1.6, 0.9, i as f32, pal[BLOS], 0.8);
        }
    }

    /// A cherry branch hanging into the top of the frame now and then.
    fn branch(&mut self) {
        let pal = self.pal;
        let x = (900.0 - self.cam * 1.25).rem_euclid(1300.0) - 200.0;
        if x > self.vw + 20.0 {
            return;
        }
        let wood = self.solid(mix(pal[TREE], [0.0; 3], 0.3), 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x - 30.0, -6.0);
        pb.cubic_to(x + 20.0, 10.0, x + 60.0, 8.0, x + 110.0, 30.0);
        self.stroke(pb.finish(), &wood, 5.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x + 40.0, 10.0);
        pb.quad_to(x + 60.0, 28.0, x + 58.0, 40.0);
        self.stroke(pb.finish(), &wood, 2.5);
        let mut r = seeded(5);
        for i in 0..26 {
            let u = r();
            let bx = x - 20.0 + u * 130.0 + (r() - 0.5) * 14.0;
            let by = -2.0 + u * 30.0 + (r() - 0.5) * 14.0;
            let s = 3.0 + r() * 3.0;
            for k in 0..5 {
                let a = k as f32 / 5.0 * TAU + i as f32;
                let c = if k % 2 == 1 { pal[BLOS] } else { pal[BLO_L] };
                self.ell(bx + a.cos() * s * 0.7, by + a.sin() * s * 0.7, s * 0.6, s * 0.42, a, c, 1.0);
            }
            self.circle(bx, by, 1.2, pal[BLOS2], 1.0);
        }
    }

    // ---------- characters ----------

    /// Kiko, drawn with her feet at the origin of the current transform.
    #[allow(clippy::too_many_arguments)]
    fn kiko(&mut self, run: bool, ph: f32, air: bool, duck: bool, hurt: bool, slashing: bool, t: f32) {
        let bob = if run { ph.sin().abs() * 1.8 } else { 0.0 };
        let saved = self.ts;
        self.ts = self.ts.pre_translate(0.0, -bob);
        if duck {
            self.ts = self.ts.pre_scale(1.1, 0.72);
        }
        // Headband tails.
        for k in 0..2 {
            let kf = k as f32;
            let w1 = (t * 13.0 + kf).sin() * 3.0;
            let w2 = (t * 13.0 - 1.4 + kf).sin() * 4.0;
            let mut pb = PathBuilder::new();
            pb.move_to(-9.0, -31.0);
            pb.cubic_to(-15.0, -31.0 + w1, -20.0, -28.0 - kf * 3.0 + w2, -27.0, -29.0 + kf * 4.0 + w2);
            let p = self.solid(if k == 1 { RED2 } else { RED }, 1.0);
            self.stroke(pb.finish(), &p, 2.6);
        }
        if !slashing {
            self.line(-10.0, -6.0, 0.0, -33.0, [40.0, 30.0, 52.0], 1.0, 3.0);
            self.line(-1.4, -29.5, 1.6, -28.5, GOLD, 1.0, 3.5);
            self.line(0.0, -30.0, 2.4, -36.0, RED2, 1.0, 2.4);
        }
        let a = if run { ph.sin() * 0.9 } else if air { 0.6 } else { 0.0 };
        let leg = |me: &mut Art, hx: f32, ang: f32, col: C3| {
            let s = me.ts;
            me.ts = s.pre_translate(hx, -8.0).pre_concat(rot(ang));
            me.rr(-2.2, 0.0, 4.4, 8.0, 2.0, col, 1.0);
            me.ell(1.2, 8.2, 3.2, 1.8, 0.0, INK, 1.0);
            me.ts = s;
        };
        leg(self, -2.0, -a, NAVY_D);
        let body = self.linear(-7.0, -20.0, 7.0, -6.0, &[(0.0, NAVY_L, 1.0), (0.5, NAVY, 1.0), (1.0, NAVY_D, 1.0)]);
        self.fill(round_rect(-7.0, -20.0, 14.0, 14.0, 5.0), &body);
        self.rr(-7.0, -13.0, 14.0, 3.0, 1.0, RED, 1.0);
        leg(self, 2.0, a, NAVY);
        if slashing {
            self.line(2.0, -16.0, 9.0, -17.0, NAVY, 1.0, 3.6);
            self.circle(10.0, -17.0, 2.1, SKIN, 1.0);
        } else {
            let s = self.ts;
            self.ts = s.pre_translate(1.0, -17.0).pre_concat(rot(if run { -a * 0.8 + 0.3 } else { 0.4 }));
            self.line(0.0, 0.0, 0.0, 7.0, NAVY, 1.0, 3.6);
            self.circle(0.0, 8.0, 2.0, SKIN, 1.0);
            self.ts = s;
        }
        self.rr(-6.0, -22.0, 12.0, 4.0, 2.0, RED, 1.0);
        let head = self.radial(-3.0, -33.0, 15.0, &[(0.0, NAVY_L, 1.0), (0.6, NAVY, 1.0), (1.0, NAVY_D, 1.0)]);
        self.fill(PathBuilder::from_circle(1.0, -28.0, 11.5), &head);
        self.ell(5.5, -26.5, 6.6, 4.6, 0.0, SKIN, 1.0);
        if hurt {
            let p = self.solid(INK, 1.0);
            let mut pb = PathBuilder::new();
            pb.move_to(2.4, -28.2);
            pb.line_to(4.6, -26.8);
            pb.line_to(2.4, -25.4);
            pb.move_to(9.4, -28.2);
            pb.line_to(7.2, -26.8);
            pb.line_to(9.4, -25.4);
            self.stroke(pb.finish(), &p, 1.3);
        } else {
            for ex in [3.6, 8.2] {
                self.ell(ex, -26.6, 1.7, 2.4, 0.0, INK, 1.0);
                self.circle(ex - 0.6, -27.6, 0.8, WHITE, 1.0);
                self.circle(ex + 0.5, -25.6, 0.35, WHITE, 1.0);
            }
        }
        self.ell(2.6, -23.8, 1.4, 0.7, 0.0, [255.0, 140.0, 170.0], 0.6);
        self.ell(9.8, -23.8, 1.2, 0.7, 0.0, [255.0, 140.0, 170.0], 0.6);
        let band = self.solid(RED, 1.0);
        self.stroke(arc(1.0, -28.0, 10.2, -2.75, -0.55), &band, 3.4);
        self.circle(-9.0, -31.0, 2.2, RED2, 1.0);
        let shine = self.solid(WHITE, 0.35);
        self.stroke(arc(1.0, -28.0, 10.6, -2.6, -1.9), &shine, 1.4);
        self.ts = saved;
    }

    /// The katana's arc, in Kiko's local coordinates.
    fn slash_fx(&mut self, slash_t: f32) {
        let k = 1.0 - slash_t / SLASH_TIME;
        let (cx, cy) = (6.0, -20.0);
        let a1 = -1.5 + k * 3.0;
        for i in 0..12 {
            let a = a1 - i as f32 * 0.12;
            if a < -1.5 {
                break;
            }
            let al = 1.0 - i as f32 / 12.0;
            let outer = self.solid([150.0, 225.0, 255.0], al * 0.45);
            self.stroke(arc(cx, cy, 25.0, a - 0.13, a), &outer, 8.0);
            let core = self.solid(WHITE, al);
            self.stroke(arc(cx, cy, 25.0, a - 0.13, a), &core, 2.6);
        }
        let (tx, ty) = (cx + a1.cos() * 30.0, cy + a1.sin() * 30.0);
        let blade = self.linear(10.0, -17.0, tx, ty, &[(0.0, [201.0, 214.0, 234.0], 1.0), (1.0, WHITE, 1.0)]);
        self.stroke(line(10.0, -17.0, tx, ty), &blade, 2.0);
        self.circle(10.0, -17.0, 2.0, GOLD, 1.0);
    }

    fn dummy(&mut self, x: f32, y: f32) {
        self.rr(x + 6.5, y + 20.0, 3.0, 14.0, 1.0, [122.0, 74.0, 42.0], 1.0);
        self.rr(x + 3.0, y + 32.0, 10.0, 2.5, 1.0, [90.0, 52.0, 32.0], 1.0);
        let straw = self.linear(x, 0.0, x + 16.0, 0.0, &[(0.0, [242.0, 211.0, 142.0], 1.0), (1.0, [198.0, 154.0, 78.0], 1.0)]);
        self.fill(oval(x + 8.0, y + 12.0, 7.5, 11.0), &straw);
        for i in -2..=2 {
            let i = i as f32;
            self.line(x + 8.0 + i * 2.4, y + 2.0, x + 8.0 + i * 2.8, y + 22.0, [150.0, 110.0, 50.0], 0.6, 0.7);
        }
        self.rr(x + 0.8, y + 6.0, 14.4, 2.6, 1.0, RED, 1.0);
        self.rr(x + 0.8, y + 15.0, 14.4, 2.6, 1.0, RED, 1.0);
        self.ell(x + 8.0, y + 1.8, 5.5, 2.4, 0.0, WHITE, 1.0);
    }

    fn bamboo(&mut self, x: f32, y: f32) {
        for (dx, h, w) in [(2.0, 40.0, 4.2), (8.0, 34.0, 4.6), (13.0, 38.0, 3.8)] {
            let top = y + 40.0 - h;
            let p = self.linear(x + dx, 0.0, x + dx + w, 0.0, &[(0.0, [159.0, 224.0, 140.0], 1.0), (1.0, [76.0, 154.0, 86.0], 1.0)]);
            self.fill(round_rect(x + dx, top, w, h, 1.5), &p);
            let mut k = top + 8.0;
            while k < y + 38.0 {
                self.rr(x + dx - 0.4, k, w + 0.8, 1.3, 0.3, [63.0, 126.0, 72.0], 1.0);
                self.rr(x + dx, k - 1.0, w * 0.6, 1.0, 0.3, WHITE, 0.85);
                k += 9.0;
            }
            self.ell(x + dx + w / 2.0, top, w * 0.6, 1.3, 0.0, WHITE, 1.0);
        }
        for (lx, ly, r) in [(0.0, 4.0, -0.5), (17.0, 2.0, 0.4), (10.0, 0.0, -0.2)] {
            self.ell(x + lx, y + ly, 6.0, 1.7, r, [92.0, 176.0, 100.0], 1.0);
        }
    }

    fn stone(&mut self, x: f32, y: f32) {
        let (st, sd) = ([184.0, 188.0, 200.0], [133.0, 138.0, 160.0]);
        let lit = 0.35 + self.wt[1] * 0.5 + self.wt[2] * 0.6;
        self.rr(x + 1.0, y + 26.0, 16.0, 4.0, 1.0, sd, 1.0);
        self.rr(x + 6.0, y + 17.0, 6.0, 10.0, 1.0, st, 1.0);
        self.rr(x + 3.0, y + 15.0, 12.0, 3.0, 1.0, sd, 1.0);
        self.rr(x + 4.0, y + 8.0, 10.0, 7.0, 1.0, st, 1.0);
        self.glow(x + 9.0, y + 11.5, 14.0, [255.0, 190.0, 110.0], 0.45 * lit);
        self.rr(x + 6.5, y + 9.5, 5.0, 4.0, 1.0, mix([255.0, 200.0, 120.0], [255.0, 240.0, 190.0], lit.min(1.0)), 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x - 1.0, y + 8.0);
        pb.line_to(x + 19.0, y + 8.0);
        pb.line_to(x + 13.0, y + 3.0);
        pb.line_to(x + 5.0, y + 3.0);
        pb.close();
        let p = self.solid(sd, 1.0);
        self.fill(pb.finish(), &p);
        let mut pb = PathBuilder::new();
        pb.move_to(x - 2.0, y + 7.5);
        pb.quad_to(x + 9.0, y - 1.0, x + 20.0, y + 7.5);
        pb.quad_to(x + 9.0, y + 4.0, x - 2.0, y + 7.5);
        let p = self.solid(WHITE, 1.0);
        self.fill(pb.finish(), &p);
        self.circle(x + 9.0, y + 1.5, 2.0, sd, 1.0);
        self.ell(x + 9.0, y + 0.4, 1.8, 0.9, 0.0, WHITE, 1.0);
    }

    fn wisp(&mut self, x: f32, y: f32, ph: f32) {
        let (cx, cy) = (x + 8.0, y + 10.0);
        let f = (self.t * 9.0 + ph).sin();
        self.glow(cx, cy, 22.0, [120.0, 220.0, 255.0], 0.45);
        let mut pb = PathBuilder::new();
        pb.move_to(cx, y - 4.0 + f);
        pb.cubic_to(cx + 9.0, y + 3.0, cx + 9.0, cy + 8.0, cx, cy + 8.0);
        pb.cubic_to(cx - 9.0, cy + 8.0, cx - 9.0, y + 3.0, cx, y - 4.0 + f);
        pb.close();
        let p = self.radial(cx - 2.0, cy + 1.0, 11.0, &[(0.0, WHITE, 1.0), (0.5, [168.0, 236.0, 255.0], 1.0), (1.0, [79.0, 182.0, 240.0], 1.0)]);
        self.fill(pb.finish(), &p);
        self.ell(cx - 2.6, cy + 1.0, 1.3, 1.9, 0.0, INK, 1.0);
        self.ell(cx + 2.6, cy + 1.0, 1.3, 1.9, 0.0, INK, 1.0);
        self.circle(cx - 3.0, cy + 0.3, 0.5, WHITE, 1.0);
        self.circle(cx + 2.2, cy + 0.3, 0.5, WHITE, 1.0);
        self.ell(cx, cy + 4.0, 1.3, 0.8, 0.0, INK, 1.0);
    }

    fn crow(&mut self, x: f32, y: f32) {
        let f = (self.t * 16.0).sin();
        let black = [28.0, 24.0, 40.0];
        self.ell(x + 12.0, y + 7.0, 8.0, 4.0, 0.0, black, 1.0);
        self.circle(x + 5.0, y + 5.0, 3.6, black, 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x + 2.0, y + 4.5);
        pb.line_to(x - 3.0, y + 6.0);
        pb.line_to(x + 2.0, y + 6.5);
        pb.close();
        let p = self.solid([255.0, 201.0, 74.0], 1.0);
        self.fill(pb.finish(), &p);
        self.circle(x + 4.2, y + 4.2, 0.8, [232.0, 224.0, 255.0], 1.0);
        let mut pb = PathBuilder::new();
        pb.move_to(x + 8.0, y + 6.0);
        pb.line_to(x + 16.0, y + 6.0);
        pb.line_to(x + 13.0 + f * 2.0, y + 6.0 - f * 9.0);
        pb.close();
        let p = self.solid([44.0, 38.0, 64.0], 1.0);
        self.fill(pb.finish(), &p);
        let mut pb = PathBuilder::new();
        pb.move_to(x + 19.0, y + 7.0);
        pb.line_to(x + 25.0, y + 5.0);
        pb.line_to(x + 24.0, y + 9.0);
        pb.close();
        let p = self.solid(black, 1.0);
        self.fill(pb.finish(), &p);
    }

    fn scroll(&mut self, x: f32, y: f32) {
        self.glow(x + 8.0, y + 5.0, 14.0, [255.0, 230.0, 160.0], 0.45);
        self.rr(x + 2.0, y + 1.0, 12.0, 8.0, 1.0, [255.0, 246.0, 224.0], 1.0);
        self.rr(x, y, 3.0, 10.0, 1.5, RED, 1.0);
        self.rr(x + 13.0, y, 3.0, 10.0, 1.5, RED, 1.0);
        self.rr(x + 5.0, y + 3.0, 6.0, 0.8, 0.3, INK, 1.0);
        self.rr(x + 5.0, y + 5.0, 4.0, 0.8, 0.3, INK, 1.0);
    }

    fn shuriken(&mut self, x: f32, y: f32) {
        let saved = self.ts;
        self.ts = saved.pre_translate(x, y).pre_concat(rot(self.t * 20.0));
        let p = self.solid([223.0, 232.0, 246.0], 1.0);
        for k in 0..4 {
            let a = k as f32 * PI / 2.0;
            let (c, s) = (a.cos(), a.sin());
            let mut pb = PathBuilder::new();
            pb.move_to(-4.0 * s, -4.0 * c);
            pb.line_to(1.2 * c, -1.2 * s);
            pb.line_to(-1.2 * c, 1.2 * s);
            pb.close();
            self.fill(pb.finish(), &p);
        }
        self.circle(0.0, 0.0, 1.0, [58.0, 64.0, 88.0], 1.0);
        self.ts = saved;
    }

    fn obj(&mut self, o: &Obj) {
        match o.kind {
            Kind::Dummy => self.dummy(o.x, o.y),
            Kind::Bamboo => self.bamboo(o.x, o.y),
            Kind::Stone => self.stone(o.x, o.y),
            Kind::Wisp => self.wisp(o.x, o.y, o.ph),
            Kind::Crow => self.crow(o.x, o.y),
        }
    }

    /// Score numbers in a tiny 3×5 block font.
    fn number(&mut self, n: u32, cx: f32, y: f32, a: f32) {
        const DIGITS: [u16; 10] = [0x7B6F, 0x2C97, 0x73E7, 0x73CF, 0x5BC9, 0x79CF, 0x79EF, 0x7292, 0x7BEF, 0x7BCF];
        let s = format!("+{n}");
        let cell = 1.6;
        let w = s.len() as f32 * 4.0 * cell;
        let mut x = cx - w / 2.0;
        for ch in s.chars() {
            let bits: u16 = match ch {
                '+' => 0x05D0,
                d => DIGITS[d.to_digit(10).unwrap_or(0) as usize],
            };
            for i in 0..15 {
                if bits >> (14 - i) & 1 == 1 {
                    let (px, py) = (x + (i % 3) as f32 * cell, y + (i / 3) as f32 * cell);
                    self.rr(px + 0.5, py + 0.5, cell, cell, 0.3, [255.0, 80.0, 140.0], a);
                    self.rr(px, py, cell, cell, 0.3, WHITE, a);
                }
            }
            x += 4.0 * cell;
        }
    }

    // ---------- the frame ----------

    pub fn draw(&mut self, g: &Game) {
        self.t = g.t;
        self.cam = g.cam;
        self.wt = sky_weights(g.cam);
        let mut pal = [[0.0; 3]; 18];
        for (i, slot) in pal.iter_mut().enumerate() {
            for (p, w) in PALS.iter().zip(self.wt) {
                let c = hex(p[i]);
                for k in 0..3 {
                    slot[k] += c[k] * w;
                }
            }
        }
        self.pal = pal;
        self.alpha = 1.0;
        self.white = false;
        self.mask = None;
        self.ts = self.base;
        if g.shake > 0.0 {
            let j = (g.t * 90.0).sin() * 2.0;
            self.ts = self.base.pre_translate(j, j * 0.5);
        }
        self.world();
        for s in &g.scrolls {
            self.scroll(s.x, s.y + (g.t * 4.0).sin() * 1.5);
        }
        for o in &g.objs {
            if o.y + o.h() >= GY - 2.0 {
                self.ell(o.x + o.w() / 2.0, GY + 1.0, o.w() * 0.55, 2.2, 0.0, self.pal[GROUND_S], 0.8);
            }
            self.obj(o);
        }
        for d in &g.debris {
            let o = &d.obj;
            let pivot = (o.x + d.dx + o.w() / 2.0, d.cut + d.dy);
            let saved = self.ts;
            let ts = saved.pre_translate(pivot.0, pivot.1).pre_concat(rot(d.rot)).pre_translate(-pivot.0, -pivot.1).pre_translate(d.dx, d.dy);
            let keep = if d.top {
                Rect::from_xywh(o.x - 10.0, o.y - 20.0, o.w() + 20.0, d.cut - o.y + 20.0)
            } else {
                Rect::from_xywh(o.x - 10.0, d.cut, o.w() + 20.0, 60.0)
            };
            self.mask = self.mask_of(keep.map(PathBuilder::from_rect), ts);
            self.ts = ts;
            self.white = d.flash > 0.0;
            self.obj(o);
            self.white = false;
            self.mask = None;
            self.ts = saved;
        }
        for s in &g.stars {
            self.shuriken(s.x, s.y);
        }
        for p in &g.parts {
            self.circle(p.x, p.y, p.r, rgb(p.c), (p.life * 2.0).min(1.0));
        }
        let shadow = if g.py < GY { 0.4 } else { 0.9 };
        self.ell(PX + 1.0, GY + 1.0, 12.0, 3.0, 0.0, self.pal[GROUND_S], shadow);
        let blink = g.inv > 0.0 && g.running() && (g.t * 16.0) as i32 % 2 == 1;
        let saved = self.ts;
        self.ts = saved.pre_translate(PX, g.py).pre_scale(KS, KS);
        if !blink {
            let run = g.running() && g.py >= GY && !g.duck;
            let hurt = g.hurt_t > 0.0 || g.phase == Phase::Dead;
            self.kiko(run, g.cam / 15.0, g.py < GY, g.duck && g.py >= GY, hurt, g.slash_t > 0.0, g.t);
        }
        if g.slash_t > 0.0 {
            self.slash_fx(g.slash_t);
        }
        self.ts = saved;
        for f in &g.flakes {
            if f.snow {
                self.circle(f.x, f.y, f.r, WHITE, 0.9);
            } else {
                self.ell(f.x, f.y, f.r * 1.4, f.r * 0.8, g.t * 2.0 + f.p, self.pal[BLOS], 0.9);
            }
        }
        self.branch();
        for p in &g.pops {
            self.number(p.value, p.x, p.y - 8.0, (p.life * 2.0).min(1.0));
        }
        if g.phase != Phase::Run {
            let veil = self.solid([11.0, 26.0, 43.0], 0.42);
            self.rect(0.0, 0.0, self.vw, H, &veil);
        }
    }

    /// The frame as packed RGB bytes (the canvas is always opaque).
    pub fn rgb(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity((self.width() * self.height() * 3) as usize);
        for px in self.pm.pixels() {
            let c = px.demultiply();
            out.extend_from_slice(&[c.red(), c.green(), c.blue()]);
        }
        out
    }

    pub fn png(&self, fast: bool) -> Vec<u8> {
        self.png_scaled(fast, 1)
    }

    /// The frame as a PNG with every pixel blown up to a crisp `k` × `k`
    /// block: the chunky pixel-art look, at a size the terminal won't blur.
    pub fn png_scaled(&self, fast: bool, k: u32) -> Vec<u8> {
        use image::codecs::png::{CompressionType, FilterType, PngEncoder};
        use image::ImageEncoder;
        let (w, h, k) = (self.width() as usize, self.height() as usize, k.max(1) as usize);
        let src = self.rgb();
        let rgb = if k == 1 {
            src
        } else {
            let mut big = Vec::with_capacity(w * h * k * k * 3);
            for y in 0..h {
                let mut line = Vec::with_capacity(w * k * 3);
                for px in src[y * w * 3..(y + 1) * w * 3].chunks(3) {
                    for _ in 0..k {
                        line.extend_from_slice(px);
                    }
                }
                for _ in 0..k {
                    big.extend_from_slice(&line);
                }
            }
            big
        };
        let mut out = Vec::new();
        let (c, f) = if fast { (CompressionType::Fast, FilterType::Sub) } else { (CompressionType::Best, FilterType::Adaptive) };
        let _ = PngEncoder::new_with_quality(&mut out, c, f).write_image(&rgb, (w * k) as u32, (h * k) as u32, image::ExtendedColorType::Rgb8);
        out
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        match self.pm.pixel(x, y) {
            Some(p) => {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue()]
            }
            None => [0, 0, 0],
        }
    }
}

/// Draw the cast and one demo frame, for tests and the README.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_a_frame_at_any_size() {
        let mut g = Game::new(3, true);
        g.start();
        for _ in 0..90 {
            g.autopilot();
            g.step(1.0 / 30.0);
        }
        for (w, h) in [(60, 28), (120, 24), (720, 300), (1080, 216)] {
            let mut art = Art::new(w, h).unwrap();
            art.draw(&g);
            assert_eq!((art.width(), art.height()), (w, h));
            // The sky is light blue at the top, the snow near-white at the bottom.
            let sky = art.pixel(w / 10, 1);
            let snow = art.pixel(w / 2, art.height() - 2);
            assert!(sky[2] > sky[0], "sky {sky:?}");
            assert!(snow.iter().all(|&c| c > 150), "snow {snow:?}");
        }
    }

    #[test]
    fn png_is_a_png() {
        let mut art = Art::new(240, 60).unwrap();
        art.draw(&Game::new(1, false));
        assert_eq!(&art.png(true)[..4], b"\x89PNG");
    }

    #[test]
    fn the_sky_turns_to_night_and_back() {
        assert_eq!(sky_weights(0.0), [1.0, 0.0, 0.0]);
        let night = sky_weights(20.0 * 2000.0);
        assert!(night[2] > 0.99);
        let morning = sky_weights(20.0 * 2400.0);
        assert!(morning[0] > 0.99);
    }
}
