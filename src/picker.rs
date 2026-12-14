//! Interactive theme switcher (`lyraline theme` / `/theme`): arrow keys move,
//! the preview follows the highlight, Enter applies, Esc cancels.

use crate::color::{BOLD, RESET};
use crate::config::{Config, Theme};
use crate::graphics;
use crate::prompt;
use crate::rpg::{Mood, Outcome, State};
use crate::segments;
use crate::shell::Shell;
use crate::sprites;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::Path;
use std::time::Duration;

/// Puts the tty into key-at-a-time mode and always puts it back.
struct RawTty {
    tty: File,
    saved: libc::termios,
}

impl RawTty {
    fn open() -> std::io::Result<RawTty> {
        let tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        let fd = tty.as_raw_fd();
        unsafe {
            let mut saved: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(fd, &mut saved) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let mut raw = saved;
            raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
            raw.c_cc[libc::VMIN] = 1;
            raw.c_cc[libc::VTIME] = 0;
            libc::tcsetattr(fd, libc::TCSANOW, &raw);
            Ok(RawTty { tty, saved })
        }
    }
}

impl Drop for RawTty {
    fn drop(&mut self) {
        // Cursor back on, line wrapping back on.
        let _ = self.tty.write_all(b"\x1b[?25h\x1b[?7h");
        let _ = self.tty.flush();
        unsafe {
            libc::tcsetattr(self.tty.as_raw_fd(), libc::TCSANOW, &self.saved);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Key {
    Up,
    Down,
    Enter,
    Cancel,
    Jump(usize),
    Other,
}

fn parse_key(b: &[u8]) -> Key {
    match b {
        [0x1b, b'[', b'A'] | [0x1b, b'O', b'A'] | [b'k'] | [0x10] => Key::Up,
        [0x1b, b'[', b'B'] | [0x1b, b'O', b'B'] | [b'j'] | [0x0e] | [b'\t'] => Key::Down,
        [b'\r'] | [b'\n'] | [b' '] => Key::Enter,
        [0x1b] | [b'q'] | [0x03] | [0x04] => Key::Cancel,
        [d @ b'1'..=b'9'] => Key::Jump((d - b'1') as usize),
        _ => Key::Other,
    }
}

struct Preview<'a> {
    cfg: &'a Config,
    state: &'a State,
    cwd: &'a Path,
    col: &'a segments::Collected,
}

impl Preview<'_> {
    /// Mini mascot with the theme's two-line prompt beside it.
    fn lines(&self, theme: &Theme) -> Vec<String> {
        let mascot = graphics::halfblock(&sprites::render(Mood::Happy, theme, 16));
        let fake = Outcome { xp: 2, combo: 7, ..Default::default() };
        let ctx = prompt::Ctx { cwd: self.cwd, status: 0, duration_ms: 3400, jobs: 0, shell: Shell::Plain };
        let p = prompt::render(&ctx, self.cfg, theme, self.state, Some(&fake), Mood::Happy, self.col, (12, 0));
        let prompt_lines: Vec<&str> = p.lines().filter(|l| !l.trim().is_empty()).collect();
        let top = mascot.len().saturating_sub(prompt_lines.len()) / 2;
        mascot
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let right = i.checked_sub(top).and_then(|j| prompt_lines.get(j)).copied().unwrap_or("");
                format!("    {m}{RESET}   {right}{RESET}")
            })
            .collect()
    }
}

fn frame(themes: &[(String, String, bool)], loaded: &[Theme], sel: usize, current: &str, preview: &Preview) -> Vec<String> {
    let t = &loaded[sel];
    let p = &t.colors;
    let mut out = vec![
        String::new(),
        format!(
            "  {}{BOLD}Theme{RESET}  {}↑/↓ move · enter apply · esc cancel{RESET}",
            p.primary.fg(),
            p.muted.fg()
        ),
        String::new(),
    ];
    let name_w = themes.iter().map(|(n, _, _)| n.chars().count()).max().unwrap_or(10) + 2;
    for (i, ((name, desc, builtin), th)) in themes.iter().zip(loaded).enumerate() {
        let c = &th.colors;
        let swatch: String = [c.void, c.surface, c.primary, c.secondary, c.accent, c.success, c.danger]
            .iter()
            .map(|x| format!("{}█", x.fg()))
            .collect();
        let here = i == sel;
        let cursor = if here { format!("{}❯", p.primary.fg()) } else { " ".into() };
        let num = format!("{}{}.", p.muted.fg(), i + 1);
        let label = if here {
            format!("{}{BOLD}{name:<name_w$}{RESET}", p.primary.fg())
        } else {
            format!("{}{name:<name_w$}", p.text.fg())
        };
        let mut tags = String::new();
        if name == current {
            tags += &format!("  {}✓ current", p.success.fg());
        }
        if !builtin {
            tags += &format!("  {}(custom)", p.muted.fg());
        }
        out.push(format!("  {cursor} {num} {label}{swatch}{RESET}  {}{desc}{tags}{RESET}", p.muted.fg()));
    }
    out.push(String::new());
    out.extend(preview.lines(t));
    out.push(String::new());
    out
}

/// Run the picker. `Ok(Some(name))` when a theme was chosen.
pub fn run(cfg: &Config) -> std::io::Result<Option<String>> {
    let themes = Theme::list();
    if themes.is_empty() {
        return Ok(None);
    }
    let loaded: Vec<Theme> = themes.iter().map(|(n, _, _)| Theme::load(n)).collect();
    let current = cfg.theme().name;
    let mut sel = themes.iter().position(|(n, _, _)| *n == current).unwrap_or(0);

    let state = State::load();
    let cwd = std::env::current_dir().unwrap_or_default();
    let col = segments::collect(&cwd, Duration::from_millis(200));
    let preview = Preview { cfg, state: &state, cwd: &cwd, col: &col };

    let mut tty = RawTty::open()?;
    // Hide cursor, clip long lines instead of wrapping (keeps the redraw exact).
    tty.tty.write_all(b"\x1b[?25l\x1b[?7l")?;
    let mut drawn = 0usize;
    let mut buf = [0u8; 16];
    let choice = loop {
        let lines = frame(&themes, &loaded, sel, &current, &preview);
        let mut s = String::new();
        if drawn > 0 {
            s += &format!("\x1b[{drawn}A");
        }
        s += "\r\x1b[J";
        for l in &lines {
            s += l;
            s += "\x1b[K\n";
        }
        drawn = lines.len();
        tty.tty.write_all(s.as_bytes())?;
        tty.tty.flush()?;

        let n = tty.tty.read(&mut buf)?;
        if n == 0 {
            break None;
        }
        match parse_key(&buf[..n]) {
            Key::Up => sel = (sel + themes.len() - 1) % themes.len(),
            Key::Down => sel = (sel + 1) % themes.len(),
            Key::Jump(i) if i < themes.len() => sel = i,
            Key::Enter => break Some(themes[sel].0.clone()),
            Key::Cancel => break None,
            _ => {}
        }
    };
    // Collapse the picker so the shell gets a clean screen back.
    let _ = tty.tty.write_all(format!("\x1b[{drawn}A\r\x1b[J").as_bytes());
    Ok(choice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(parse_key(b"\x1b[A"), Key::Up);
        assert_eq!(parse_key(b"\x1b[B"), Key::Down);
        assert_eq!(parse_key(b"j"), Key::Down);
        assert_eq!(parse_key(b"\r"), Key::Enter);
        assert_eq!(parse_key(b"\x1b"), Key::Cancel);
        assert_eq!(parse_key(b"\x03"), Key::Cancel);
        assert_eq!(parse_key(b"3"), Key::Jump(2));
        assert_eq!(parse_key(b"x"), Key::Other);
    }
}
