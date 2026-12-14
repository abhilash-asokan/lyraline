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
use std::path::Path;
use std::time::Duration;

/// Puts the terminal into key-at-a-time mode and always puts it back.
/// `tty` is written to, `input` read from (the same device on Unix; the
/// console's input and output on Windows).
struct RawTty {
    tty: File,
    input: File,
    #[cfg(unix)]
    saved: libc::termios,
    #[cfg(windows)]
    _raw: crate::win::RawInput,
}

impl RawTty {
    #[cfg(unix)]
    fn open() -> std::io::Result<RawTty> {
        use std::os::unix::io::AsRawFd;
        let tty = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        let input = tty.try_clone()?;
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
            Ok(RawTty { tty, input, saved })
        }
    }

    #[cfg(windows)]
    fn open() -> std::io::Result<RawTty> {
        let tty = OpenOptions::new().read(true).write(true).open("CONOUT$")?;
        let input = OpenOptions::new().read(true).write(true).open("CONIN$")?;
        let _raw = crate::win::RawInput::new(&input)?;
        Ok(RawTty { tty, input, _raw })
    }
}

impl Drop for RawTty {
    fn drop(&mut self) {
        // Cursor back on, line wrapping back on.
        let _ = self.tty.write_all(b"\x1b[?25h\x1b[?7h");
        let _ = self.tty.flush();
        #[cfg(unix)]
        unsafe {
            use std::os::unix::io::AsRawFd;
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

/// One row in a picker.
pub struct Item {
    pub label: String,
    /// Already-coloured decoration drawn between label and description.
    pub swatch: String,
    pub desc: String,
}

fn frame(title: &str, items: &[Item], sel: usize, current: Option<usize>, preview: &[String], t: &Theme) -> Vec<String> {
    let p = &t.colors;
    let mut out = vec![
        String::new(),
        format!("  {}{BOLD}{title}{RESET}  {}↑/↓ move · enter apply · esc cancel{RESET}", p.primary.fg(), p.muted.fg()),
        String::new(),
    ];
    let name_w = items.iter().map(|i| i.label.chars().count()).max().unwrap_or(10) + 2;
    for (i, it) in items.iter().enumerate() {
        let here = i == sel;
        let cursor = if here { format!("{}❯", p.primary.fg()) } else { " ".into() };
        let num = format!("{}{}.", p.muted.fg(), i + 1);
        let label = if here {
            format!("{}{BOLD}{:<name_w$}{RESET}", p.primary.fg(), it.label)
        } else {
            format!("{}{:<name_w$}", p.text.fg(), it.label)
        };
        let tag = if current == Some(i) { format!("  {}✓ current", p.success.fg()) } else { String::new() };
        out.push(format!("  {cursor} {num} {label}{}{RESET}  {}{}{tag}{RESET}", it.swatch, p.muted.fg(), it.desc));
    }
    out.push(String::new());
    out.extend(preview.iter().cloned());
    out.push(String::new());
    out
}

/// A generic arrow-key list. `preview(i)` gives the lines under the list for
/// the highlighted row, `theme(i)` the colours to draw the picker in.
pub fn choose(
    title: &str,
    items: &[Item],
    current: Option<usize>,
    preview: &dyn Fn(usize) -> Vec<String>,
    theme: &dyn Fn(usize) -> Theme,
) -> std::io::Result<Option<usize>> {
    if items.is_empty() {
        return Ok(None);
    }
    let mut sel = current.unwrap_or(0).min(items.len() - 1);
    let mut tty = RawTty::open()?;
    // Hide cursor, clip long lines instead of wrapping (keeps the redraw exact).
    tty.tty.write_all(b"\x1b[?25l\x1b[?7l")?;
    let mut drawn = 0usize;
    let mut buf = [0u8; 16];
    let choice = loop {
        let lines = frame(title, items, sel, current, &preview(sel), &theme(sel));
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

        let n = tty.input.read(&mut buf)?;
        if n == 0 {
            break None;
        }
        match parse_key(&buf[..n]) {
            Key::Up => sel = (sel + items.len() - 1) % items.len(),
            Key::Down => sel = (sel + 1) % items.len(),
            Key::Jump(i) if i < items.len() => sel = i,
            Key::Enter => break Some(sel),
            Key::Cancel => break None,
            _ => {}
        }
    };
    // Collapse the picker so the shell gets a clean screen back.
    let _ = tty.tty.write_all(format!("\x1b[{drawn}A\r\x1b[J").as_bytes());
    Ok(choice)
}

/// The `/theme` switcher. `Ok(Some(name))` when a theme was chosen.
pub fn run(cfg: &Config) -> std::io::Result<Option<String>> {
    let themes = Theme::list();
    let loaded: Vec<Theme> = themes.iter().map(|(n, _, _)| Theme::load(n)).collect();
    let current = cfg.theme().name;
    let state = State::load();
    let cwd = std::env::current_dir().unwrap_or_default();
    let col = segments::collect(&cwd, Duration::from_millis(200));
    let preview = Preview { cfg, state: &state, cwd: &cwd, col: &col };
    let items: Vec<Item> = themes
        .iter()
        .zip(&loaded)
        .map(|((name, desc, builtin), th)| {
            let c = &th.colors;
            Item {
                label: name.clone(),
                swatch: [c.void, c.surface, c.primary, c.secondary, c.accent, c.success, c.danger]
                    .iter()
                    .map(|x| format!("{}█", x.fg()))
                    .collect(),
                desc: if *builtin { desc.clone() } else { format!("{desc} (custom)") },
            }
        })
        .collect();
    let cur = themes.iter().position(|(n, _, _)| *n == current);
    let pick = choose("Theme", &items, cur, &|i| preview.lines(&loaded[i]), &|i| loaded[i].clone())?;
    Ok(pick.map(|i| themes[i].0.clone()))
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
