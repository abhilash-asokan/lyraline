//! Lyra, the mascot, drawn as hi-bit pixel art at any resolution.
//!
//! She is described as shapes (ellipses, bands, stars) in a 240×260 design
//! space and sampled onto an `n`-wide pixel grid, so the same art gives a
//! crisp 56-wide sprite for image terminals and a 32-wide one for half-block
//! text. A one-pixel dark outline is added around the silhouette. Every
//! colour comes from the theme, so she re-skins with it.

use crate::color::Rgb;
use crate::config::Theme;
use crate::graphics::Pixels;
use crate::rpg::Mood;

const DESIGN_W: f32 = 240.0;
const DESIGN_H: f32 = 260.0;

/// Pixel rows for an `n`-wide sprite.
pub fn height_for(n: usize) -> usize {
    ((n as f32) * DESIGN_H / DESIGN_W).round() as usize
}

struct Ink {
    hair: Rgb,
    hair2: Rgb,
    skin: Rgb,
    skin_shade: Rgb,
    blush: Rgb,
    line: Rgb,
    outline: Rgb,
    iris: [Rgb; 3],
    lens: [Rgb; 3],
    lens_glint: Rgb,
    jacket: Rgb,
    jacket_dark: Rgb,
    lapel: Rgb,
    shirt: Rgb,
    mouth: Rgb,
    tongue: Rgb,
    accent: Rgb,
    accent_glint: Rgb,
    cool: Rgb,
    cool_glint: Rgb,
}

const WHITE: Rgb = Rgb(255, 255, 255);

impl Ink {
    fn new(t: &Theme) -> Ink {
        let p = &t.colors;
        let hair = p.hair.unwrap_or(p.primary);
        let eyes = p.eyes.unwrap_or(p.secondary);
        let jacket = p.clothes.unwrap_or(p.secondary.darken(0.3));
        let blush = p.blush.unwrap_or(p.skin.mix(p.primary, 0.45));
        let mouth = p.mouth.unwrap_or(p.danger);
        let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
        Ink {
            hair,
            hair2: p.hair2.unwrap_or(hair.darken(0.4)),
            skin: p.skin,
            skin_shade: p.skin.mix(blush, 0.3).darken(0.03),
            blush,
            line: p.outline.mix(p.surface, 0.35),
            outline: p.outline,
            iris: [eyes, eyes.darken(0.25), eyes.darken(0.5)],
            lens: [p.accent, warm, p.primary],
            lens_glint: p.accent.mix(WHITE, 0.7),
            jacket,
            jacket_dark: jacket.darken(0.2),
            lapel: jacket.darken(0.4),
            shirt: p.primary.mix(WHITE, 0.6),
            mouth,
            tongue: mouth.mix(WHITE, 0.35),
            accent: p.accent,
            accent_glint: p.accent.mix(WHITE, 0.8),
            cool: p.secondary,
            cool_glint: p.secondary.mix(WHITE, 0.7),
        }
    }
}

/// How far (x, y) is from an ellipse centre, in radii: ≤ 1 is inside.
fn ell(x: f32, y: f32, cx: f32, cy: f32, rx: f32, ry: f32) -> f32 {
    ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2)
}

fn in_star(x: f32, y: f32, cx: f32, cy: f32, outer: f32, inner: f32) -> bool {
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let r = if i % 2 == 1 { inner } else { outer };
            let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect();
    let mut inside = false;
    let mut j = 9;
    for i in 0..10 {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Quantise 0..1 into `n` flat bands, the way pixel art shades.
fn band(t: f32, n: usize) -> usize {
    ((t.clamp(0.0, 0.999) * n as f32) as usize).min(n - 1)
}

fn sample(x: f32, y: f32, mood: Mood, k: &Ink, look: Look) -> Option<Rgb> {
    let dx = x - 120.0;
    let mut c: Option<Rgb> = None;
    let mut skin = false;

    let hair = || {
        let t = band((x + y - 60.0) / 380.0, 4) as f32 / 3.0;
        let h = k.hair.mix(k.hair2, t);
        if y < 118.0 && (x * 0.8 + y) % 44.0 < 5.0 {
            h.mix(WHITE, 0.45)
        } else {
            h
        }
    };

    // Back hair.
    if ell(x, y, 120.0, 122.0, 94.0, 100.0) <= 1.0
        || (y > 120.0 && y < 224.0 && dx.abs() < 92.0 - (y - 200.0).max(0.0) * 0.6)
    {
        c = Some(hair());
    }
    // Jacket, lapels and shirt.
    if y >= 198.0 {
        let kk = y - 198.0;
        if dx.abs() <= 60.0 + kk * 0.6 {
            c = Some(if kk > 40.0 && dx.abs() > 50.0 + kk * 0.6 - 6.0 { k.jacket_dark } else { k.jacket });
        }
        let v = 24.0 - kk * 0.7;
        if dx.abs() < v + 10.0 && v > -8.0 {
            c = Some(k.lapel);
        }
        if dx.abs() < v {
            c = Some(k.shirt);
        }
    }
    // Face, lit from the upper left.
    let f = ell(x, y, 120.0, 132.0, 72.0, 76.0);
    if f <= 1.0 {
        c = Some(if ell(x, y, 112.0, 126.0, 72.0, 76.0) <= 1.0 { k.skin } else { k.skin_shade });
        skin = true;
    }
    // Zigzag bangs and side locks.
    if f <= 1.04 {
        let tri = ((((x - 34.0) / 24.0) % 2.0 + 2.0) % 2.0 - 1.0).abs();
        if y < 84.0 + 30.0 * (1.0 - tri) || (dx.abs() > 64.0 && y < 196.0) {
            c = Some(hair());
            skin = false;
        }
    }
    // Cowlick.
    let a = ell(x, y, 132.0, 20.0, 16.0, 16.0);
    if a > 0.45 && a <= 1.0 && x > 128.0 && y < 26.0 {
        c = Some(k.hair);
    }
    // Star hairclip.
    if in_star(x, y, 182.0, 104.0, 12.0, 5.0) {
        c = Some(if ell(x, y, 179.0, 100.0, 3.0, 3.0) <= 1.0 { WHITE } else { k.cool });
    }
    // Aviators pushed up on the hair.
    for gx in [64.0, 132.0] {
        if x >= gx && x <= gx + 44.0 && (54.0..=78.0).contains(&y) {
            let edge = x - gx < 4.0 || gx + 44.0 - x < 4.0 || y - 54.0 < 4.0 || 78.0 - y < 4.0;
            c = Some(if edge {
                k.line
            } else if x - gx < 14.0 && y - 54.0 < 10.0 {
                k.lens_glint
            } else {
                k.lens[band((y - 54.0) / 24.0, 3)]
            });
        }
    }
    if x > 108.0 && x < 132.0 && y > 62.0 && y < 68.0 {
        c = Some(k.line);
    }
    // Eyes.
    for ex in [92.0, 148.0] {
        if look.blink && mood != Mood::Sleepy {
            // Closed: a soft downward arc where the eye was.
            let z = ell(x, y, ex, 140.0, 15.0, 9.0);
            if z > 0.5 && z <= 1.1 && y > 141.0 {
                c = Some(k.line);
            } else if ell(x, y, ex, 144.0, 17.0, 19.0) <= 1.0 && c != Some(k.line) {
                c = Some(k.skin);
            }
            continue;
        }
        match mood {
            Mood::Idle => {
                if ell(x, y, ex, 144.0, 14.0, 17.0) <= 1.0 {
                    c = Some(k.iris[band((y - 127.0) / 34.0, 3)]);
                }
                if ell(x, y, ex + 5.0, 134.0, 6.0, 6.0) <= 1.0 {
                    c = Some(WHITE);
                }
                let l = ell(x, y, ex, 140.0, 19.0, 20.0);
                if l > 1.0 && l < 1.45 && y < 128.0 {
                    c = Some(k.line);
                }
            }
            Mood::Happy => {
                let h = ell(x, y, ex, 148.0, 14.0, 13.0);
                if h > 0.5 && h <= 1.05 && y < 148.0 {
                    c = Some(k.line);
                }
            }
            Mood::Hyped => {
                if in_star(x, y, ex, 142.0, 21.0, 9.0) {
                    c = Some(if ell(x, y, ex - 3.0, 136.0, 4.0, 4.0) <= 1.0 { k.accent_glint } else { k.accent });
                }
            }
            Mood::Shocked => {
                let o = ell(x, y, ex, 142.0, 16.0, 16.0);
                if o <= 1.2 {
                    c = Some(k.line);
                }
                if o <= 0.8 {
                    c = Some(WHITE);
                }
                if o <= 0.14 {
                    c = Some(k.line);
                }
            }
            Mood::Sleepy => {
                let z = ell(x, y, ex, 138.0, 14.0, 11.0);
                if z > 0.5 && z <= 1.05 && y > 140.0 {
                    c = Some(k.line);
                }
            }
        }
    }
    if mood == Mood::Shocked && ell(x, y, 50.0, 112.0, 7.0, 11.0) <= 1.0 {
        c = Some(if y < 108.0 { k.cool_glint } else { k.cool });
    }
    // Blush.
    if skin && (ell(x, y, 70.0, 168.0, 13.0, 7.0) <= 1.0 || ell(x, y, 170.0, 168.0, 13.0, 7.0) <= 1.0) {
        c = Some(k.blush);
    }
    // Mouth.
    match mood {
        Mood::Idle | Mood::Sleepy => {
            let m = ell(x, y, 120.0, 170.0, 12.0, 10.0);
            if m > 0.45 && m <= 1.05 && y > 172.0 {
                c = Some(k.line);
            }
        }
        _ => {
            if ell(x, y, 120.0, 172.0, 15.0, 14.0) <= 1.0 && y >= 171.0 {
                c = Some(if ell(x, y, 120.0, 184.0, 9.0, 5.0) <= 1.0 { k.tongue } else { k.mouth });
            }
        }
    }
    outfit(x, y, look.outfit, k, c)
}

/// Top of the hair at column `x`, in design units.
fn head_top(x: f32) -> f32 {
    let t = ((x - 120.0) / 94.0).clamp(-1.0, 1.0);
    122.0 - 100.0 * (1.0 - t * t).sqrt()
}

fn in_tri(x: f32, y: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let s = |p: (f32, f32), q: (f32, f32)| (x - q.0) * (p.1 - q.1) - (p.0 - q.0) * (y - q.1);
    let (d1, d2, d3) = (s(a, b), s(b, c), s(c, a));
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

fn outfit(x: f32, y: f32, o: Outfit, k: &Ink, c: Option<Rgb>) -> Option<Rgb> {
    match o {
        Outfit::None => c,
        Outfit::Santa => {
            let top = head_top(x);
            let red = Rgb(214, 38, 62).mix(k.accent_glint, 0.0);
            if ell(x, y, 214.0, 12.0, 11.0, 11.0) <= 1.0 {
                return Some(if ell(x, y, 210.0, 8.0, 4.0, 4.0) <= 1.0 { WHITE } else { Rgb(236, 232, 240) });
            }
            if (x - 120.0).abs() < 84.0 && y >= top - 2.0 && y < top + 16.0 {
                return Some(if (x as i32 / 10 + y as i32 / 6) % 3 == 0 { Rgb(226, 222, 234) } else { WHITE });
            }
            if in_tri(x, y, (38.0, head_top(38.0) + 4.0), (202.0, head_top(202.0) + 4.0), (212.0, 14.0)) && y < top + 2.0 {
                return Some(if x > 150.0 + (y - 20.0) * 0.4 { red.darken(0.25) } else { red });
            }
            c
        }
        Outfit::Witch => {
            let hat = Rgb(46, 26, 74);
            if ell(x, y, 120.0, 44.0, 112.0, 11.0) <= 1.0 {
                return Some(if y > 44.0 { hat.darken(0.3) } else { hat.lighten(0.08) });
            }
            if in_tri(x, y, (62.0, 40.0), (178.0, 40.0), (150.0, 0.0)) {
                if y > 28.0 && y < 38.0 {
                    return Some(k.accent);
                }
                return Some(if x > 132.0 { hat.darken(0.2) } else { hat });
            }
            c
        }
        Outfit::Party => {
            if ell(x, y, 84.0, 4.0, 7.0, 7.0) <= 1.0 {
                return Some(k.accent_glint);
            }
            if in_tri(x, y, (58.0, 44.0), (116.0, 30.0), (84.0, 6.0)) {
                let stripe = ((x + y * 1.4) / 12.0) as i32 % 2 == 0;
                return Some(if stripe { k.accent } else { k.cool });
            }
            c
        }
        Outfit::Sakura => {
            const PETALS: [(f32, f32); 8] =
                [(18.0, 34.0), (224.0, 58.0), (12.0, 150.0), (230.0, 186.0), (30.0, 238.0), (210.0, 244.0), (62.0, 10.0), (176.0, 14.0)];
            if c.is_none() {
                for (px, py) in PETALS {
                    let e = ell(x, y, px, py, 7.0, 4.5);
                    if e <= 1.0 {
                        let pink = Rgb(255, 183, 213);
                        return Some(if e < 0.3 { pink.lighten(0.5) } else { pink });
                    }
                }
            }
            c
        }
    }
}

/// How Lyra is drawn beyond her mood.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Look {
    pub blink: bool,
    pub outfit: Outfit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outfit {
    #[default]
    None,
    Santa,
    Witch,
    Party,
    Sakura,
}

impl Outfit {
    /// What she wears today: a party hat on your birthday (`MM-DD`),
    /// a Santa hat in December, a witch hat in October, sakura in spring.
    pub fn for_date(month: u32, day: u32, birthday: &str) -> Outfit {
        if birthday.trim() == format!("{month:02}-{day:02}") {
            return Outfit::Party;
        }
        match (month, day) {
            (12, _) => Outfit::Santa,
            (10, _) => Outfit::Witch,
            (3, 20..) | (4, _) => Outfit::Sakura,
            _ => Outfit::None,
        }
    }

    pub fn today(cfg: &crate::config::Config, now: i64) -> Outfit {
        if !cfg.mascot.seasonal {
            return Outfit::None;
        }
        let lt = crate::time::local(now);
        Outfit::for_date(lt.month, lt.day, &cfg.mascot.birthday)
    }
}

/// Lyra in `mood`, `n` pixels wide.
pub fn render(mood: Mood, t: &Theme, n: usize) -> Pixels {
    render_look(mood, t, n, Look::default())
}

// ── Sprite packs ────────────────────────────────────────────────────────────

/// Folder holding sprite packs: one sub-folder of PNGs per pack.
pub fn packs_dir() -> std::path::PathBuf {
    crate::config::config_dir().join("sprites")
}

/// The pack chosen with `[mascot] sprite`, if it exists. Read once per process.
fn active_pack() -> Option<&'static std::path::PathBuf> {
    static PACK: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    PACK.get_or_init(|| {
        let name = crate::config::Config::load().mascot.sprite;
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let dir = packs_dir().join(name);
        dir.is_dir().then_some(dir)
    })
    .as_ref()
}

/// A pack's art for `mood`, `n` pixels wide: `<mood>.png`, else `idle.png`.
/// Scaled nearest-neighbour; pixels under half opacity are transparent.
pub fn from_pack(dir: &std::path::Path, mood: Mood, n: usize) -> Option<Pixels> {
    let path = [dir.join(format!("{}.png", mood.name())), dir.join("idle.png")].into_iter().find(|p| p.is_file())?;
    let img = image::open(path).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let rows = ((h as f32 * n as f32 / w as f32).round() as u32).max(1);
    let small = image::imageops::resize(&img, n as u32, rows, image::imageops::FilterType::Nearest);
    Some(
        (0..rows)
            .map(|y| {
                (0..n as u32)
                    .map(|x| {
                        let p = small.get_pixel(x, y).0;
                        (p[3] >= 128).then_some(Rgb(p[0], p[1], p[2]))
                    })
                    .collect()
            })
            .collect(),
    )
}

/// The mascot in `mood` with a [`Look`]: the active sprite pack if there is
/// one, otherwise Lyra (blinking, seasonal outfit).
pub fn render_look(mood: Mood, t: &Theme, n: usize, look: Look) -> Pixels {
    if let Some(px) = active_pack().and_then(|d| from_pack(d, mood, n.max(8))) {
        return px;
    }
    lyra(mood, t, n, look)
}

/// Lyra herself, ignoring any sprite pack.
pub fn lyra(mood: Mood, t: &Theme, n: usize, look: Look) -> Pixels {
    let n = n.max(8);
    let rows = height_for(n);
    let k = Ink::new(t);
    let u = DESIGN_W / n as f32;
    let grid: Pixels = (0..rows)
        .map(|gy| (0..n).map(|gx| sample((gx as f32 + 0.5) * u, (gy as f32 + 0.5) * u, mood, &k, look)).collect())
        .collect();
    // One-pixel outline around the silhouette.
    let filled = |x: isize, y: isize| -> bool {
        x >= 0 && y >= 0 && (y as usize) < rows && (x as usize) < n && grid[y as usize][x as usize].is_some()
    };
    let mut out = grid.clone();
    for y in 0..rows {
        for x in 0..n {
            if grid[y][x].is_none() {
                let (xi, yi) = (x as isize, y as isize);
                if filled(xi + 1, yi) || filled(xi - 1, yi) || filled(xi, yi + 1) || filled(xi, yi - 1) {
                    out[y][x] = Some(k.outline);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn packs_scale_and_fall_back_to_idle() {
        let dir = std::env::temp_dir().join(format!("lyra-pack-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 4x2: left half opaque red, right half transparent.
        let mut img = image::RgbaImage::new(4, 2);
        for y in 0..2 {
            for x in 0..2 {
                img.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
        img.save(dir.join("idle.png")).unwrap();
        let px = from_pack(&dir, Mood::Hyped, 8).unwrap(); // no hyped.png: idle
        assert_eq!((px[0].len(), px.len()), (8, 4));
        assert_eq!(px[0][0], Some(Rgb(255, 0, 0)));
        assert_eq!(px[0][7], None);
        assert!(from_pack(&dir.join("missing"), Mood::Idle, 8).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    use super::*;

    #[test]
    fn renders_every_mood_at_every_size() {
        let t = Theme::builtin("miami-vice").unwrap();
        for n in [24, 32, 56, 80] {
            for m in Mood::ALL {
                let px = render(m, &t, n);
                assert_eq!(px.len(), height_for(n));
                assert!(px.iter().all(|r| r.len() == n));
            }
        }
    }

    #[test]
    fn moods_look_different() {
        let t = Theme::builtin("miami-vice").unwrap();
        let idle = render(Mood::Idle, &t, 56);
        for m in [Mood::Happy, Mood::Hyped, Mood::Shocked, Mood::Sleepy] {
            assert_ne!(render(m, &t, 56), idle, "{m:?}");
        }
    }

    #[test]
    fn blink_and_outfits_change_her() {
        let t = Theme::builtin("miami-vice").unwrap();
        let base = render(Mood::Idle, &t, 56);
        let blink = render_look(Mood::Idle, &t, 56, Look { blink: true, ..Default::default() });
        assert_ne!(base, blink);
        for o in [Outfit::Santa, Outfit::Witch, Outfit::Party, Outfit::Sakura] {
            let px = render_look(Mood::Happy, &t, 56, Look { outfit: o, ..Default::default() });
            assert_ne!(px, render(Mood::Happy, &t, 56), "{o:?}");
            assert_eq!(px.len(), height_for(56));
        }
    }

    #[test]
    fn outfit_calendar() {
        assert_eq!(Outfit::for_date(12, 24, ""), Outfit::Santa);
        assert_eq!(Outfit::for_date(10, 31, ""), Outfit::Witch);
        assert_eq!(Outfit::for_date(4, 2, ""), Outfit::Sakura);
        assert_eq!(Outfit::for_date(3, 1, ""), Outfit::None);
        assert_eq!(Outfit::for_date(12, 24, "12-24"), Outfit::Party);
        assert_eq!(Outfit::for_date(7, 9, "07-09"), Outfit::Party);
    }

    #[test]
    fn every_theme_draws_her() {
        for name in ["miami-vice", "sakura-cyber", "tokyo-neon", "mecha-hud", "gameboy-pocket"] {
            let t = Theme::builtin(name).unwrap();
            let px = render(Mood::Happy, &t, 32);
            let filled = px.iter().flatten().filter(|c| c.is_some()).count();
            assert!(filled > 32 * 20, "{name}: {filled}");
        }
    }
}
