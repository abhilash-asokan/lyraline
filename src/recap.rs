//! Weekly recap: `lyraline recap` in the terminal, `--png` for a shareable
//! card, and a one-line summary on Monday's splash.

use crate::color::{Rgb, BOLD, RESET};
use crate::config::Theme;
use crate::rpg::{level_for, Day, Mood, State};
use crate::time;

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

pub struct Week {
    /// (weekday 0 = Sunday, that day's numbers), oldest first.
    pub days: Vec<(usize, Day)>,
    pub xp: u64,
    pub cmds: u32,
    pub commits: u32,
    pub pushes: u32,
    pub tests: u32,
    pub best_combo: u32,
    pub quests: u32,
    pub level_from: u32,
    pub level_to: u32,
}

impl Week {
    /// Seven days ending `end_days_ago` days before `now` (0 = including today).
    pub fn collect(s: &State, now: i64, end_days_ago: i64) -> Week {
        let mut days = Vec::new();
        for d in (end_days_ago..end_days_ago + 7).rev() {
            let t = now - d * 86_400;
            let lt = time::local(t);
            days.push((lt.wday as usize, s.daily.get(&lt.date_key()).cloned().unwrap_or_default()));
        }
        let sum = |f: fn(&Day) -> u32| days.iter().map(|(_, d)| f(d)).sum::<u32>();
        let xp = days.iter().map(|(_, d)| d.xp as u64).sum::<u64>();
        // XP earned after the window, so we can find the level at its end.
        let later: u64 = (0..end_days_ago).map(|d| s.daily.get(&time::date_key_days_ago(now, d)).map(|x| x.xp as u64).unwrap_or(0)).sum();
        let at_end = s.xp.saturating_sub(later);
        Week {
            xp,
            cmds: sum(|d| d.cmds),
            commits: sum(|d| d.commits),
            pushes: sum(|d| d.pushes),
            tests: sum(|d| d.tests),
            quests: days.iter().filter(|(_, d)| d.quest_done).count() as u32,
            best_combo: days.iter().map(|(_, d)| d.best_combo).max().unwrap_or(0),
            level_from: level_for(at_end.saturating_sub(xp)),
            level_to: level_for(at_end),
            days,
        }
    }

    pub fn busiest(&self) -> Option<(&'static str, u32)> {
        self.days
            .iter()
            .filter(|(_, d)| d.cmds > 0)
            .max_by_key(|(_, d)| d.cmds)
            .map(|(w, d)| (DAYS[*w], d.cmds))
    }

    pub fn levels_gained(&self) -> u32 {
        self.level_to.saturating_sub(self.level_from)
    }

    /// The splash's Monday line.
    pub fn summary(&self) -> String {
        let mut parts = vec![format!("+{} xp", self.xp), format!("{} commits", self.commits)];
        if self.levels_gained() > 0 {
            parts.push(format!("+{} LV", self.levels_gained()));
        }
        if self.best_combo >= 3 {
            parts.push(format!("best combo {}x", self.best_combo));
        }
        if let Some((d, _)) = self.busiest() {
            parts.push(format!("busiest {d}"));
        }
        parts.join(" · ")
    }
}

fn heat(t: &Theme, n: u32, max: u32) -> Rgb {
    let p = &t.colors;
    if n == 0 {
        return p.surface;
    }
    let f = n as f32 / max.max(1) as f32;
    let warm = p.warm.unwrap_or(p.accent);
    if f < 0.5 { p.surface.mix(p.primary, 0.4 + f) } else { p.primary.mix(warm, (f - 0.5) * 2.0) }
}

pub fn print(w: &Week, t: &Theme, name: &str) {
    let p = &t.colors;
    println!();
    println!("  {}{BOLD}Weekly recap{RESET}  {}last 7 days{RESET}", p.primary.fg(), p.muted.fg());
    println!();
    let row = |k: &str, v: String| println!("  {}{k:<14}{RESET}{v}", p.muted.fg());
    let lv = if w.levels_gained() > 0 {
        format!("{}{BOLD}LV {} → {}{RESET}  (+{})", p.accent.fg(), w.level_from, w.level_to, w.levels_gained())
    } else {
        format!("LV {}", w.level_to)
    };
    row("level", lv);
    row("xp earned", format!("{}{BOLD}+{}{RESET}", p.success.fg(), w.xp));
    row("commands", w.cmds.to_string());
    row("commits", w.commits.to_string());
    row("pushes", w.pushes.to_string());
    row("test runs", w.tests.to_string());
    row("best combo", format!("{}x", w.best_combo));
    row("quests", format!("{}/7", w.quests));
    if let Some((d, n)) = w.busiest() {
        row("busiest day", format!("{d} ({n} commands)"));
    }
    println!();
    let max = w.days.iter().map(|(_, d)| d.cmds).max().unwrap_or(0);
    let heads: String = w.days.iter().map(|(wd, _)| format!("{:<4}", &DAYS[*wd][..2])).collect();
    let cells: String =
        w.days.iter().map(|(_, d)| format!("{} ", crate::color::heat_cell(heat(t, d.cmds, max), d.cmds, max, 3))).collect();
    println!("  {}{:<14}{heads}{RESET}", p.muted.fg(), "");
    println!("  {}{:<14}{cells}{RESET}", p.muted.fg(), "activity");
    println!();
    println!("  {}{name}{RESET}  {}“{}”{RESET}\n", p.primary.fg(), p.text.fg(), quip(w));
    println!("  {}Share it: lyraline recap --png recap.png{RESET}\n", p.muted.fg());
}

fn quip(w: &Week) -> &'static str {
    if w.cmds == 0 {
        "A quiet week. Rest is part of the grind."
    } else if w.levels_gained() >= 2 {
        "Multiple level-ups?! Legendary week."
    } else if w.best_combo >= 25 {
        "That combo streak was unreal."
    } else if w.commits >= 20 {
        "So many commits. The repo is glowing."
    } else {
        "Solid week. Let's go again!"
    }
}

// ── PNG card ────────────────────────────────────────────────────────────────

/// 3×5 pixel font, one row of three bits per byte.
fn glyph(c: char) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 6, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '3' => [6, 1, 2, 1, 6],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 6, 1, 6],
        '6' => [3, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 6],
        ':' => [0, 2, 0, 2, 0],
        '+' => [0, 2, 7, 2, 0],
        '-' => [0, 0, 7, 0, 0],
        '.' => [0, 0, 0, 0, 2],
        '/' => [1, 1, 2, 4, 4],
        '%' => [5, 1, 2, 4, 5],
        '>' => [4, 2, 1, 2, 4],
        _ => [0; 5],
    }
}

pub(crate) struct Canvas {
    pub(crate) img: image::RgbaImage,
}

impl Canvas {
    /// Blend `c` over the area at `alpha` (0..1): panels that let the art show through.
    pub(crate) fn shade(&mut self, x: u32, y: u32, w: u32, h: u32, c: Rgb, alpha: f32) {
        let (iw, ih) = self.img.dimensions();
        for yy in y..(y + h).min(ih) {
            for xx in x..(x + w).min(iw) {
                let p = self.img.get_pixel(xx, yy).0;
                let m = Rgb(p[0], p[1], p[2]).mix(c, alpha);
                self.img.put_pixel(xx, yy, image::Rgba([m.0, m.1, m.2, 255]));
            }
        }
    }

    pub(crate) fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, c: Rgb) {
        let (iw, ih) = self.img.dimensions();
        for yy in y..(y + h).min(ih) {
            for xx in x..(x + w).min(iw) {
                self.img.put_pixel(xx, yy, image::Rgba([c.0, c.1, c.2, 255]));
            }
        }
    }

    /// Returns the x after the text.
    pub(crate) fn text(&mut self, x: u32, y: u32, s: &str, scale: u32, c: Rgb) -> u32 {
        let mut cx = x;
        for ch in s.chars() {
            let g = glyph(ch);
            for (row, bits) in g.iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 {
                        self.rect(cx + col * scale, y + row as u32 * scale, scale, scale, c);
                    }
                }
            }
            cx += 4 * scale;
        }
        cx
    }
}

/// A 1200×630 card: Lyra on the left, the week's numbers on the right.
pub fn png(w: &Week, t: &Theme, name: &str) -> Vec<u8> {
    let p = &t.colors;
    let (cw, ch) = (1200u32, 630u32);
    let mut cv = Canvas { img: image::RgbaImage::new(cw, ch) };
    for y in 0..ch {
        let c = p.void.mix(p.surface, y as f32 / ch as f32 * 0.6);
        cv.rect(0, y, cw, 1, c);
    }
    // Lyra, 7 image pixels per sprite pixel.
    let mood = if w.levels_gained() > 0 { Mood::Hyped } else { Mood::Happy };
    let sprite = crate::sprites::render(mood, t, 56);
    let px = 7;
    let top = (ch - sprite.len() as u32 * px) / 2;
    for (y, row) in sprite.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            if let Some(c) = c {
                cv.rect(60 + x as u32 * px, top + y as u32 * px, px, px, *c);
            }
        }
    }
    let x0 = 520;
    cv.text(x0, 60, "WEEKLY RECAP", 9, p.primary);
    cv.text(x0, 130, &format!("{name} - LV {}", w.level_to), 5, p.muted);
    let lines = [
        (format!("+{} XP", w.xp), p.success),
        (format!("{} COMMITS  {} PUSHES", w.commits, w.pushes), p.text),
        (format!("BEST COMBO {}X", w.best_combo), p.accent),
        (
            match w.busiest() {
                Some((d, _)) => format!("BUSIEST: {d}"),
                None => "QUIET WEEK".into(),
            },
            p.secondary,
        ),
    ];
    for (i, (s, c)) in lines.iter().enumerate() {
        cv.text(x0, 200 + i as u32 * 56, s, 7, *c);
    }
    if w.levels_gained() > 0 {
        cv.text(x0, 430, &format!("LEVEL UP > {} TO {}", w.level_from, w.level_to), 5, p.accent);
    }
    let max = w.days.iter().map(|(_, d)| d.cmds).max().unwrap_or(0);
    for (i, (wd, d)) in w.days.iter().enumerate() {
        let x = x0 + i as u32 * 88;
        cv.rect(x, 490, 72, 72, heat(t, d.cmds, max));
        cv.text(x + 18, 576, &DAYS[*wd][..2], 5, p.muted);
    }
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = cv.img.write_to(&mut out, image::ImageFormat::Png);
    out.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn week_sums_and_levels() {
        let now = 1_800_000_000;
        let mut s = State::default();
        for d in 0..7 {
            let day = s.daily.entry(time::date_key_days_ago(now, d)).or_default();
            day.cmds = 10 + d as u32;
            day.xp = 30;
            day.commits = 2;
        }
        s.xp = 260;
        let w = Week::collect(&s, now, 0);
        assert_eq!(w.days.len(), 7);
        assert_eq!(w.xp, 210);
        assert_eq!(w.commits, 14);
        assert_eq!(w.level_to, level_for(260));
        assert_eq!(w.level_from, level_for(50));
        assert!(w.summary().contains("+210 xp"));
        assert_eq!(&png(&w, &Theme::builtin("miami-vice").unwrap(), "Lyra")[..4], b"\x89PNG");
    }

    #[test]
    fn last_week_skips_today() {
        let now = 1_800_000_000;
        let mut s = State::default();
        s.daily.entry(time::date_key_days_ago(now, 0)).or_default().xp = 999;
        s.xp = 999;
        let w = Week::collect(&s, now, 1);
        assert_eq!(w.xp, 0);
        assert_eq!(w.level_to, 1);
    }
}
