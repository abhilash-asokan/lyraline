//! `lyraline share`: a 1200×630 image in the spirit of the splash (Lyra, the
//! neon wordmark, your numbers) on the theme's synthwave wallpaper. Made to post.

use crate::config::{Config, Theme};
use crate::game::{Tier, ACHIEVEMENTS};
use crate::recap::Canvas;
use crate::rpg::{Mood, State};
use crate::sprites::{self, Look, Outfit};

const W: u32 = 1200;
const H: u32 = 630;

pub fn png(cfg: &Config, theme: &Theme, s: &State, mood: Mood, now: i64, today: &str) -> Vec<u8> {
    let p = &theme.colors;
    let bg = crate::background::render(theme, W, H);
    let mut cv = Canvas { img: image::DynamicImage::ImageRgb8(bg).to_rgba8() };
    // Dim the wallpaper so the text reads, darker behind the numbers.
    cv.shade(0, 0, W, H, p.void, 0.35);
    cv.shade(540, 40, 620, 550, p.void, 0.55);

    // Lyra, in today's outfit.
    let look = Look { blink: false, outfit: Outfit::today(cfg, now) };
    let art = sprites::render_look(mood, theme, 56, look);
    let px = 8;
    let top = H.saturating_sub(art.len() as u32 * px) / 2;
    for (y, row) in art.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if let Some(c) = c {
                cv.rect(50 + x as u32 * px, top + y as u32 * px, px, px, *c);
            }
        }
    }

    // The glowing wordmark.
    let (logo, _, _) = crate::logo::png(theme, 84);
    if let Ok(img) = image::load_from_memory(&logo) {
        let img = img.to_rgba8();
        let x = 560 + (600u32.saturating_sub(img.width())) / 2;
        image::imageops::overlay(&mut cv.img, &img, x as i64, 52);
    }

    let x = 580;
    let (_, _, frac) = s.progress();
    cv.text(x, 200, &format!("LV {}", s.level()), 8, p.accent);
    cv.text(x + 230, 212, &format!("{} XP", s.xp), 5, p.muted);
    // XP bar, primary to warm.
    let bar_w = 540;
    cv.rect(x, 256, bar_w, 14, p.surface);
    let filled = (bar_w as f32 * frac).round() as u32;
    let warm = p.warm.unwrap_or(p.accent);
    for i in 0..filled {
        cv.rect(x + i, 256, 1, 14, p.primary.mix(warm, i as f32 / bar_w as f32));
    }

    let streak = s.current_streak(today);
    let mut y = 300;
    let mut line = |cv: &mut Canvas, text: &str, c| {
        cv.text(x, y, &text.to_uppercase(), 5, c);
        y += 46;
    };
    if streak > 0 {
        line(&mut cv, &format!("{streak} day streak - best {}", s.best_streak), warm);
    }
    line(&mut cv, &format!("best combo {}x", s.best_combo), p.secondary);
    line(&mut cv, &format!("{} commits  {} pushes", s.commits, s.pushes), p.text);
    let got = ACHIEVEMENTS.iter().filter(|a| s.achievements.contains_key(a.id)).count();
    let end = cv.text(x, y, &format!("TROPHIES {got}/{}", ACHIEVEMENTS.len()), 5, p.text);
    // One coloured square per tier, with its count.
    let mut tx = end + 24;
    for t in Tier::ALL {
        let n = ACHIEVEMENTS.iter().filter(|a| a.tier == t && s.achievements.contains_key(a.id)).count();
        cv.rect(tx, y + 2, 20, 20, t.color());
        tx = cv.text(tx + 28, y, &n.to_string(), 5, t.color()) + 16;
    }

    cv.text(x, H - 64, &format!("{} - {}", cfg.mascot.name, theme.name).to_uppercase(), 4, p.muted);
    cv.text(x, H - 38, "GITHUB.COM/ABHILASH-ASOKAN/LYRALINE", 3, p.muted);

    let mut out = std::io::Cursor::new(Vec::new());
    let _ = cv.img.write_to(&mut out, image::ImageFormat::Png);
    out.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_a_png_of_the_right_size() {
        let cfg = Config::default();
        let bytes = png(&cfg, &cfg.theme(), &State::default(), Mood::Happy, 0, "2026-12-14");
        let img = image::load_from_memory(&bytes).unwrap();
        assert_eq!((img.width(), img.height()), (W, H));
    }
}
