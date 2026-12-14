use crate::color::{Rgb, BOLD, RESET};
use crate::config::{Config, IconSet, Theme};
use crate::graphics;
use crate::prompt::xp_bar;
use crate::rpg::{Mood, State};
use crate::segments::{git, system};
use crate::sprites;
use crate::terminal_caps::{self, Graphics};
use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

const GAP: usize = 3;
const RIGHT_W: usize = 50;

fn glyph(c: char) -> [&'static str; 5] {
    match c.to_ascii_uppercase() {
        'A' => [".###.", "#...#", "#####", "#...#", "#...#"],
        'B' => ["####.", "#...#", "####.", "#...#", "####."],
        'C' => [".####", "#....", "#....", "#....", ".####"],
        'D' => ["####.", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "####.", "#....", "#####"],
        'F' => ["#####", "#....", "####.", "#....", "#...."],
        'G' => [".####", "#....", "#..##", "#...#", ".###."],
        'H' => ["#...#", "#...#", "#####", "#...#", "#...#"],
        'I' => ["###", ".#.", ".#.", ".#.", "###"],
        'J' => ["..###", "...#.", "...#.", "#..#.", ".##.."],
        'K' => ["#...#", "#..#.", "###..", "#..#.", "#...#"],
        'L' => ["#....", "#....", "#....", "#....", "#####"],
        'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "####.", "#....", "#...."],
        'Q' => [".###.", "#...#", "#.#.#", "#..#.", ".##.#"],
        'R' => ["####.", "#...#", "####.", "#..#.", "#...#"],
        'S' => [".####", "#....", ".###.", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => ["#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
        'X' => ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
        'Y' => ["#...#", ".#.#.", "..#..", "..#..", "..#.."],
        'Z' => ["#####", "...#.", "..#..", ".#...", "#####"],
        '0' => [".###.", "#..##", "#.#.#", "##..#", ".###."],
        '1' => [".#.", "##.", ".#.", ".#.", "###"],
        '2' => ["####.", "....#", ".###.", "#....", "#####"],
        '3' => ["####.", "....#", ".###.", "....#", "####."],
        '4' => ["#..#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "####."],
        '6' => [".###.", "#....", "####.", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", "..#.."],
        '8' => [".###.", "#...#", ".###.", "#...#", ".###."],
        '9' => [".###.", "#...#", ".####", "....#", ".###."],
        '/' => ["....#", "...#.", "..#..", ".#...", "#...."],
        '-' => [".....", ".....", "#####", ".....", "....."],
        '.' => [".", ".", ".", ".", "#"],
        '!' => ["#", "#", "#", ".", "#"],
        _ => ["..", "..", "..", "..", ".."],
    }
}

/// Chunky block-font banner with a left→right gradient between two colors.
pub fn banner(text: &str, from: Rgb, to: Rgb) -> (Vec<String>, usize) {
    let glyphs: Vec<[&str; 5]> = text.chars().map(glyph).collect();
    let width: usize = glyphs.iter().map(|g| g[0].len() + 1).sum::<usize>().saturating_sub(1);
    let mut rows = vec![String::new(); 5];
    for (r, row) in rows.iter_mut().enumerate() {
        let mut x = 0usize;
        for (gi, g) in glyphs.iter().enumerate() {
            for ch in g[r].chars() {
                if ch == '#' {
                    let t = if width > 1 { x as f32 / (width - 1) as f32 } else { 0.0 };
                    row.push_str(&format!("{}█", from.mix(to, t).fg()));
                } else {
                    row.push(' ');
                }
                x += 1;
            }
            if gi + 1 < glyphs.len() {
                row.push(' ');
                x += 1;
            }
        }
        row.push_str(RESET);
    }
    (rows, width)
}

/// Run a probe on its own thread; the caller decides how long to wait on it.
fn spawn_probe<T: Send + 'static>(f: impl FnOnce() -> Option<T> + Send + 'static) -> mpsc::Receiver<Option<T>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx
}

fn heat_color(n: u32, max: u32, t: &Theme) -> Rgb {
    let p = &t.colors;
    if n == 0 {
        return p.surface;
    }
    let f = n as f32 / max.max(1) as f32;
    p.surface.mix(p.success, 0.35 + 0.65 * f)
}

pub fn render(cfg: &Config, theme: &Theme, state: &State, mood: Mood, now: i64) -> String {
    let p = &theme.colors;
    let nerd = cfg.icons == IconSet::Nerd;
    let cwd = std::env::current_dir().unwrap_or_default();

    // Slow-ish probes in parallel, each with a ceiling.
    let batt_rx = spawn_probe(system::battery);
    let repo = git::find_repo(&cwd);
    let commits_rx = repo.clone().map(|r| spawn_probe(move || git::commits_per_day(&r.workdir, now, 7)));
    let chip = system::chip().unwrap_or_else(|| "unknown chip".into());
    let mem = system::memory_gb();

    let mut right: Vec<String> = Vec::new();
    let (ban, _) = banner(&cfg.splash.banner, p.primary, p.secondary);
    right.extend(ban);
    right.push(String::new());

    let local = crate::time::local(now);
    let greet = match local.hour {
        5..=11 => "good morning",
        12..=17 => "good afternoon",
        18..=22 => "good evening",
        _ => "burning the midnight oil",
    };
    let user = std::env::var("USER").unwrap_or_else(|_| "dev".into());
    right.push(format!(
        "{}{}lyraline v{}{} · {greet}, {}{user}{}",
        p.muted.fg(),
        BOLD,
        env!("CARGO_PKG_VERSION"),
        RESET.to_owned() + &p.muted.fg(),
        p.primary.fg(),
        RESET
    ));

    // System line
    let batt = batt_rx.recv_timeout(Duration::from_millis(150)).ok().flatten();
    let mut sys = format!("{}{} {chip}", p.secondary.fg(), if nerd { "\u{f179}" } else { "cpu" });
    if let Some(m) = mem {
        sys += &format!("{}  ·  {}{} {m} GB", p.muted.fg(), p.secondary.fg(), if nerd { "\u{f2db}" } else { "mem" });
    }
    if let Some((pct, ac)) = batt {
        let icon = if !nerd {
            "bat"
        } else if ac {
            "\u{f0e7}"
        } else if pct > 75 {
            "\u{f240}"
        } else if pct > 40 {
            "\u{f242}"
        } else if pct > 15 {
            "\u{f243}"
        } else {
            "\u{f244}"
        };
        let c = if pct <= 15 && !ac { p.danger } else { p.success };
        sys += &format!("{}  ·  {}{icon} {pct}%", p.muted.fg(), c.fg());
    }
    sys += &format!("{}  ·  {}", p.muted.fg(), terminal_caps::name());
    right.push(sys + RESET);

    // Level + XP bar
    let (into, need, frac) = state.progress();
    let bar = xp_bar(frac, 18, '█', '░');
    let filled = bar.chars().filter(|c| *c == '█').count();
    right.push(format!(
        "{}{BOLD}LV {}{RESET}  {}{}{}{}{RESET}  {}{:>3}%  {into}/{need} xp{RESET}",
        p.accent.fg(),
        state.level(),
        p.primary.fg(),
        "█".repeat(filled),
        p.surface.lighten(0.08).fg(),
        "█".repeat(18 - filled),
        p.muted.fg(),
        (frac * 100.0).round() as u32
    ));

    // Combo + HP
    let (filled, total) = state.hearts();
    let (h, he) = if nerd { ("\u{f004}", "\u{f08a}") } else { ("♥", "♡") };
    right.push(format!(
        "{}{}{}{}  {}combo {}{BOLD}{}x{RESET}{}  ·  best {}  ·  {} cmds{RESET}",
        p.danger.fg(),
        h.repeat(filled),
        p.muted.fg(),
        he.repeat(total - filled),
        p.muted.fg(),
        p.accent.fg(),
        state.combo,
        p.muted.fg(),
        state.best_combo,
        state.commands
    ));
    right.push(String::new());

    // 7-day heatmap: repo commits if we're in a repo, else LyraLine's own log.
    let repo_counts = commits_rx.and_then(|rx| rx.recv_timeout(Duration::from_millis(200)).ok().flatten());
    let (label, counts): (&str, Vec<u32>) = match repo_counts {
        Some(c) if c.iter().any(|n| *n > 0) => ("commits", c),
        _ => {
            let c: Vec<u32> = (0..7)
                .rev()
                .map(|d| {
                    let k = crate::time::date_key_days_ago(now, d);
                    state.daily.get(&k).map(|day| day.cmds).unwrap_or(0)
                })
                .collect();
            ("activity", c)
        }
    };
    let max = counts.iter().copied().max().unwrap_or(0);
    let days = ["S", "M", "T", "W", "T", "F", "S"];
    let mut heads = format!("{}{:<11}", p.muted.fg(), label);
    let mut cells = format!("{}{:<11}", p.muted.fg(), format!("{} total", counts.iter().sum::<u32>()));
    for i in 0..7 {
        let wday = (local.wday as i64 - 6 + i as i64).rem_euclid(7) as usize;
        heads += &format!("{} ", days[wday]);
        cells += &format!("{}■ ", heat_color(counts[i], max, theme).fg());
    }
    right.push(heads + RESET);
    right.push(cells + RESET);
    right.push(String::new());

    right.push(format!(
        "{}{}{}{RESET}{} “{}”{RESET}",
        p.primary.fg(),
        BOLD,
        cfg.mascot.name,
        p.text.fg(),
        mood.quip(now as u64)
    ));

    // Pick sprite size for the available width.
    let width = terminal_caps::width();
    let base = sprites::render(mood, theme);
    let scale = match cfg.splash.scale {
        1 | 2 => cfg.splash.scale as usize,
        _ if width >= sprites::WIDTH * 2 + GAP + RIGHT_W => 2,
        _ if width >= sprites::WIDTH + GAP + RIGHT_W => 1,
        _ => 0,
    };

    let mut out = String::from("\n");
    if scale == 0 {
        for l in &right {
            out += &format!("  {l}\n");
        }
        out.push('\n');
        return out;
    }
    let px = graphics::scale(&base, scale);
    let (cols, rows) = graphics::cell_size(&px);
    let pad = rows.saturating_sub(right.len()) / 2;
    let line_at = |i: usize| -> &str { if i >= pad { right.get(i - pad).map(|s| s.as_str()).unwrap_or("") } else { "" } };
    let total_rows = rows.max(right.len());

    match terminal_caps::graphics() {
        Graphics::HalfBlock => {
            let left = graphics::halfblock(&px);
            for i in 0..total_rows {
                // Centre a short sprite against a taller text column.
                let top = right.len().saturating_sub(rows) / 2;
                let l = i.checked_sub(top).and_then(|j| left.get(j)).cloned().unwrap_or_else(|| " ".repeat(cols));
                out += &format!("  {l}{}{}\n", " ".repeat(GAP), line_at(i));
            }
        }
        g => {
            let png = graphics::to_png(&base, 12);
            let img = if g == Graphics::Kitty { graphics::kitty(&png, cols, rows) } else { graphics::iterm(&png, cols, rows) };
            // Reserve the rows first so drawing never scrolls, then draw the image
            // at the saved cursor and write the text column beside it.
            out += &"\n".repeat(total_rows);
            out += &format!("\x1b[{total_rows}A\x1b7  {img}\x1b8");
            for i in 0..total_rows {
                out += &format!("\x1b[{}C{}\n", cols + 2 + GAP, line_at(i));
            }
        }
    }
    out.push('\n');
    out
}

pub fn print(cfg: &Config, theme: &Theme, state: &State, mood: Mood, now: i64) {
    let s = render(cfg, theme, state, mood, now);
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(s.as_bytes());
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_are_rectangular() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789/-.! ".chars() {
            let g = glyph(c);
            assert!(g.iter().all(|r| r.len() == g[0].len()), "{c}");
        }
    }

    #[test]
    fn banner_has_five_rows() {
        let (rows, w) = banner("LYRA//OS", Rgb(255, 0, 0), Rgb(0, 0, 255));
        assert_eq!(rows.len(), 5);
        assert_eq!(w, 8 * 5 + 7); // 8 five-wide glyphs + 7 gaps
    }
}
