use crate::color::{Rgb, BOLD, RESET};
use crate::config::{Config, IconSet, Theme};
use crate::graphics;
use crate::rpg::{Mood, State};
use crate::segments::{git, system};
use crate::logo;
use crate::sprites;
use crate::terminal_caps::{self, Graphics};
use std::io::Write;
use std::sync::mpsc;
use std::time::Duration;

const GAP: usize = 4;
/// Text column width the layout plans for.
const RIGHT_W: usize = 72;
/// Wordmark width in columns.
const LOGO_COLS: usize = 46;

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
    let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
    if f < 0.5 {
        p.surface.mix(p.primary, 0.35 + f * 1.3)
    } else if f < 0.85 {
        p.primary.mix(warm, (f - 0.5) / 0.35)
    } else {
        warm.mix(p.accent, (f - 0.85) / 0.15)
    }
}

/// XP bar as a pink → orange → gold gradient of ▰, the rest ▱.
fn gradient_bar(frac: f32, width: usize, t: &Theme) -> String {
    let p = &t.colors;
    let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
    let n = ((frac.clamp(0.0, 1.0) * width as f32).round() as usize).min(width);
    let mut s = String::new();
    for i in 0..n {
        let x = i as f32 / (width.max(2) - 1) as f32;
        let c = if x < 0.5 { p.primary.mix(warm, x * 2.0) } else { warm.mix(p.accent, (x - 0.5) * 2.0) };
        s += &format!("{}▰", c.fg());
    }
    s += &format!("{}{}", p.surface.lighten(0.12).fg(), "▱".repeat(width - n));
    s + RESET
}

/// A two-line cheat-sheet of the commands people reach for most.
fn command_hints(theme: &Theme) -> Vec<String> {
    let p = &theme.colors;
    let others = Theme::list().len().saturating_sub(1);
    let dot = format!("{}  ·  ", p.muted.fg());
    let cmd = |c: &str| format!("{}{c}", p.secondary.fg());
    let arg = |a: &str| format!("{}{a}", p.muted.fg());
    vec![
        format!(
            "{}{:<12}{}{BOLD}{}{RESET}{}  ({others} more){dot}{} {}",
            p.muted.fg(),
            "theme",
            p.primary.fg(),
            theme.name,
            p.muted.fg(),
            cmd("lyraline theme set"),
            arg("<name>"),
        ) + RESET,
        format!(
            "{}{:<12}{}{dot}{}{dot}{}{dot}{}",
            p.muted.fg(),
            "commands",
            cmd("theme list"),
            cmd("stats"),
            cmd("mascot"),
            cmd("--help"),
        ) + RESET,
    ]
}

pub fn render(cfg: &Config, theme: &Theme, state: &State, mood: Mood, now: i64) -> String {
    let p = &theme.colors;
    let nerd = cfg.icons == IconSet::Nerd;
    let cwd = std::env::current_dir().unwrap_or_default();
    let gfx = terminal_caps::graphics();
    let width = terminal_caps::width();

    // Slow-ish probes in parallel, each with a ceiling.
    let batt_rx = spawn_probe(system::battery);
    let repo = git::find_repo(&cwd);
    let commits_rx = repo.clone().map(|r| spawn_probe(move || git::commits_per_day(&r.workdir, now, 7)));
    let chip = system::chip().unwrap_or_else(|| "unknown chip".into());
    let mem = system::memory_gb();

    let wide = width >= 22 + GAP + RIGHT_W + 4;
    let logo_cols = LOGO_COLS;

    // Text column. The wordmark sits on top: an image on graphics terminals
    // (drawn later, rows reserved here), shaded half-blocks elsewhere.
    let mut right: Vec<String> = Vec::new();
    let logo_img = if gfx == Graphics::HalfBlock { None } else { Some(logo::png(theme, 160)) };
    let logo_img_rows = logo_img
        .as_ref()
        .map(|(_, w, h)| ((logo_cols as f32 * *h as f32 / *w as f32) / terminal_caps::cell_aspect()).round().max(2.0) as usize)
        .unwrap_or(0);
    let logo_lines = if gfx == Graphics::HalfBlock { logo::halfblock(theme) } else { Vec::new() };
    let logo_rows = if gfx == Graphics::HalfBlock { logo_lines.len() } else { logo_img_rows };
    right.extend(logo_lines);
    right.resize(logo_rows, String::new());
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
        "{}v{} · {greet}, {}{BOLD}{user}{RESET}",
        p.muted.fg(),
        env!("CARGO_PKG_VERSION"),
        p.primary.fg(),
    ));
    right.push(String::new());

    // System line.
    let batt = batt_rx.recv_timeout(Duration::from_millis(150)).ok().flatten();
    let sep = format!("{}   ", RESET);
    let mut sys = format!("{}{}  {}{chip}", p.secondary.fg(), if nerd { "\u{f2db}" } else { "cpu" }, p.text.fg());
    if let Some(m) = mem {
        sys += &format!("{sep}{}{}  {}{m} GB", p.primary.fg(), if nerd { "\u{f035b}" } else { "mem" }, p.text.fg());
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
        sys += &format!("{sep}{}{icon}  {}{pct}%", c.fg(), p.text.fg());
    }
    right.push(sys + RESET);
    right.push(format!(
        "{}{}  {}{}{RESET}",
        p.warm.unwrap_or(p.accent).fg(),
        if nerd { "\u{f489}" } else { ">_" },
        p.text.fg(),
        terminal_caps::name()
    ));
    right.push(String::new());

    // Level + XP bar.
    let (into, need, frac) = state.progress();
    right.push(format!(
        "{}{BOLD}{} LV {}{RESET}  {}  {}{into}/{need} xp · {}%{RESET}",
        p.accent.fg(),
        if nerd { "\u{f005}" } else { "*" },
        state.level(),
        gradient_bar(frac, 24, theme),
        p.muted.fg(),
        (frac * 100.0).round() as u32
    ));

    // HP + combo.
    let (filled, total) = state.hearts();
    let (h, he) = if nerd { ("\u{f004} ", "\u{f08a} ") } else { ("♥ ", "♡ ") };
    right.push(format!(
        "{}{}{}{}  {}{} combo {}{BOLD}{}x{RESET}{}   best {}   {} cmds{RESET}",
        p.primary.fg(),
        h.repeat(filled),
        p.surface.lighten(0.2).fg(),
        he.repeat(total - filled),
        p.warm.unwrap_or(p.danger).fg(),
        if nerd { "\u{f06d}" } else { "" },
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
    let mut heads = format!("{}{:<12}", p.muted.fg(), label);
    let mut cells = format!("{}{:<12}", p.muted.fg(), format!("{} total", counts.iter().sum::<u32>()));
    for i in 0..7 {
        let wday = (local.wday as i64 - 6 + i as i64).rem_euclid(7) as usize;
        heads += &format!("{:<3}", days[wday]);
        cells += &format!("{}██ ", heat_color(counts[i], max, theme).fg());
    }
    right.push(heads + RESET);
    right.push(cells + RESET);
    right.push(String::new());

    if cfg.splash.hints {
        right.extend(command_hints(theme));
        right.push(String::new());
    }

    right.push(format!(
        "{}{BOLD}{}{RESET}  {}“{}”{RESET}",
        p.primary.fg(),
        cfg.mascot.name,
        p.text.fg(),
        mood.quip(now as u64)
    ));

    let mut out = String::from("\n");
    if !wide {
        // Narrow window: text column only (wordmark as half-blocks).
        if gfx != Graphics::HalfBlock {
            let lines = logo::halfblock(theme);
            right.splice(0..logo_rows, lines);
        }
        for l in &right {
            out += &format!("  {l}\n");
        }
        out.push('\n');
        return out;
    }

    let total_rows = right.len();
    let line_at = |i: usize| -> &str { right.get(i).map(|s| s.as_str()).unwrap_or("") };
    match gfx {
        Graphics::HalfBlock => {
            // Mascot as half-blocks, as tall as the text column allows.
            let room = width.saturating_sub(GAP + RIGHT_W + 4);
            let n = match cfg.splash.scale {
                1 => 24,
                2 => 32,
                _ => (total_rows * 2 * 240 / 260).min(room).clamp(20, 36),
            };
            let left = graphics::halfblock(&sprites::render(mood, theme, n));
            let rows = left.len();
            let top = total_rows.saturating_sub(rows) / 2;
            for i in 0..total_rows.max(rows) {
                let l = i.checked_sub(top).and_then(|j| left.get(j)).cloned().unwrap_or_else(|| " ".repeat(n));
                out += &format!("  {l}{}{}\n", " ".repeat(GAP), line_at(i));
            }
        }
        g => {
            // Mascot image as tall as the text column; cols from the cell shape.
            let rows = total_rows;
            let cols = ((rows as f32 * terminal_caps::cell_aspect()) * 240.0 / 260.0).round() as usize;
            let png = graphics::to_png(&sprites::render(mood, theme, 56), 8);
            let draw = |png: &[u8], c: usize, r: usize| {
                if g == Graphics::Kitty { graphics::kitty(png, c, r) } else { graphics::iterm(png, c, r) }
            };
            let text_x = cols + 2 + GAP;
            // Reserve the rows so drawing never scrolls, then draw both images
            // at saved cursor positions and write the text column beside them.
            out += &"\n".repeat(total_rows);
            out += &format!("\x1b[{total_rows}A\x1b7  {}\x1b8", draw(&png, cols, rows));
            if let Some((logo_png, _, _)) = &logo_img {
                out += &format!("\x1b7\x1b[{text_x}C{}\x1b8", draw(logo_png, logo_cols, logo_rows));
            }
            for i in 0..total_rows {
                out += &format!("\x1b[{text_x}C{}\n", line_at(i));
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
    fn gradient_bar_is_fixed_width() {
        let t = Theme::builtin("miami-vice").unwrap();
        for f in [0.0, 0.3, 1.0] {
            let bar = gradient_bar(f, 24, &t);
            assert_eq!(bar.chars().filter(|c| *c == '▰' || *c == '▱').count(), 24);
        }
    }
}
