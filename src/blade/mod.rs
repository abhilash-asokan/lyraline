//! `lyraline blade`: Kiko's frost blade, a ninja runner in the terminal.
//!
//! The game is drawn as smooth vector art (art.rs). Terminals with the kitty
//! graphics protocol (Ghostty, Kitty, WezTerm) get every frame as a real
//! image; everything else gets the same picture in ▀ half-blocks.

// The game loop is Unix-only for now; on Windows only --frame and --bench run.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

mod art;
mod input;
mod sim;

use crate::rpg::State;
use art::Art;
use sim::{Game, Phase, H, W};
use std::path::Path;
use std::time::Instant;

/// Kitty image id for the game's frames.
const IMG: u32 = 7362;

/// Render one demo frame to a PNG: `meters` along the course, `width` pixels wide.
pub fn still(out: &Path, meters: u32, width: u32) -> std::io::Result<()> {
    let mut g = Game::new(11, true);
    g.start();
    g.cam = meters as f32 * 20.0;
    for _ in 0..150 {
        g.autopilot();
        g.step(1.0 / 30.0);
    }
    // Catch Kiko mid-swing.
    g.slash();
    g.step(0.09);
    let mut art = Art::new(width).ok_or_else(|| std::io::Error::other("bad size"))?;
    art.draw(&g);
    std::fs::write(out, art.png(false))
}

/// How long drawing and encoding a full-resolution frame takes, in ms.
pub fn bench(width: u32) -> (f64, f64, usize) {
    let mut g = Game::new(5, true);
    g.start();
    let mut art = Art::new(width).expect("size");
    let (mut draw, mut enc, mut bytes) = (0.0, 0.0, 0);
    for _ in 0..60 {
        g.autopilot();
        g.step(1.0 / 30.0);
        let t = Instant::now();
        art.draw(&g);
        draw += t.elapsed().as_secs_f64() * 1000.0;
        let t = Instant::now();
        bytes += art.png(true).len();
        enc += t.elapsed().as_secs_f64() * 1000.0;
    }
    (draw / 60.0, enc / 60.0, bytes / 60)
}

/// Where the game sits in the window, and how big its image is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Layout {
    kitty: bool,
    term: (usize, usize),
    col0: usize,
    row0: usize,
    cols: usize,
    rows: usize,
    pw: u32,
}

impl Layout {
    fn now(kitty: bool) -> Layout {
        use crate::terminal_caps::{cell_px, height, width};
        Layout::fit(kitty, width().max(20), height().max(8), cell_px().unwrap_or((9.0, 18.0)))
    }

    fn fit(kitty: bool, tc: usize, tr: usize, (cw, ch): (f32, f32)) -> Layout {
        let avail = tr.saturating_sub(3).max(4);
        let (mut cols, mut rows, pw);
        if kitty {
            cols = tc;
            rows = ((cols as f32 * cw * H / W) / ch).ceil() as usize;
            if rows > avail {
                rows = avail;
                cols = (((rows as f32 * ch) * W / H) / cw).floor() as usize;
            }
            cols = cols.min(tc);
            pw = ((cols as f32 * cw) as u32).clamp(120, 1280);
        } else {
            cols = tc;
            rows = ((cols as f32 * H / W) / 2.0).ceil() as usize;
            if rows > avail {
                rows = avail;
                cols = ((rows * 2) as f32 * W / H) as usize;
            }
            cols = cols.min(tc);
            pw = cols as u32;
        }
        let col0 = (tc - cols) / 2 + 1;
        let row0 = 2 + (avail - rows) / 2;
        Layout { kitty, term: (tc, tr), col0, row0, cols, rows, pw }
    }
}

fn pill(bg: (u8, u8, u8), fg: (u8, u8, u8), s: &str) -> String {
    format!("\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m {s} \x1b[0m", bg.0, bg.1, bg.2, fg.0, fg.1, fg.2)
}

fn hud(g: &Game, best: u32) -> String {
    let face = match g.phase {
        Phase::Dead => "(×_×)",
        _ if g.hurt_t > 0.0 => "(>_<)",
        _ if g.combo >= 5 => "(★ω★)",
        _ if g.slash_t > 0.0 => "(｀∀´)",
        _ => "(｀・ω・´)",
    };
    let hearts: String = (0..3).map(|i| if i < g.hp { '♥' } else { '♡' }).collect();
    let call = if g.call_t > 0.0 { format!("   \x1b[38;2;127;232;208m{}\x1b[0m", g.call) } else { String::new() };
    format!(
        "{}  \x1b[38;2;255;122;162m{hearts}\x1b[0m  \x1b[1;38;2;255;255;255m{}\x1b[0m \x1b[38;2;125;151;176mbest {}  {} m\x1b[0m  \x1b[38;2;191;232;255m✦ {}\x1b[0m{call}",
        pill((255, 143, 184), (58, 10, 30), &format!("{face} KIKO")),
        g.score,
        best.max(g.score),
        g.meters(),
        g.ammo
    )
}

fn footer(g: &Game) -> String {
    let dim = "\x1b[38;2;125;151;176m";
    let hi = "\x1b[1;38;2;255;255;255m";
    match g.phase {
        Phase::Ready => format!("{hi}Space{dim} to start · {hi}X{dim} slash · {hi}C{dim} shuriken · {hi}↓{dim} duck · {hi}P{dim} pause · {hi}Esc{dim} quit\x1b[0m"),
        Phase::Run => format!("{dim}space jump · x slash · c shuriken · ↓ duck · p pause · esc quit\x1b[0m"),
        Phase::Paused => format!("{hi}Paused{dim} · P to carry on · Esc to quit\x1b[0m"),
        Phase::Dead => format!(
            "{hi}Defeated{dim} · {} · {} m · +{} XP   {hi}Space{dim} to go again · {hi}Esc{dim} to quit\x1b[0m",
            g.score,
            g.meters(),
            g.run_xp()
        ),
    }
}

/// ▀ half-blocks: each cell shows two pixels, top in the foreground colour.
fn halfblock(art: &Art, lay: &Layout, out: &mut String) {
    use std::fmt::Write;
    let h = art.height();
    for r in 0..lay.rows {
        let _ = write!(out, "\x1b[{};{}H", lay.row0 + r, lay.col0);
        let (mut last_fg, mut last_bg) = ([0u8; 3], [0u8; 3]);
        let mut first = true;
        for x in 0..lay.cols.min(art.width() as usize) {
            let y = (r * 2) as u32;
            let top = art.pixel(x as u32, y.min(h - 1));
            let bot = art.pixel(x as u32, (y + 1).min(h - 1));
            if first || top != last_fg {
                let _ = write!(out, "\x1b[38;2;{};{};{}m", top[0], top[1], top[2]);
                last_fg = top;
            }
            if first || bot != last_bg {
                let _ = write!(out, "\x1b[48;2;{};{};{}m", bot[0], bot[1], bot[2]);
                last_bg = bot;
            }
            first = false;
            out.push('▀');
        }
        out.push_str("\x1b[0m");
    }
}

/// The frame as one kitty graphics command, replacing the last one in place.
fn kitty(art: &Art, lay: &Layout, out: &mut String) {
    use base64::Engine;
    use std::fmt::Write;
    let b64 = base64::engine::general_purpose::STANDARD.encode(art.png(true));
    let _ = write!(out, "\x1b[{};{}H", lay.row0, lay.col0);
    let chunks: Vec<&[u8]> = b64.as_bytes().chunks(4096).collect();
    for (i, c) in chunks.iter().enumerate() {
        let more = usize::from(i + 1 < chunks.len());
        let data = std::str::from_utf8(c).unwrap_or("");
        if i == 0 {
            let _ = write!(out, "\x1b_Ga=T,f=100,i={IMG},p=1,c={},r={},C=1,q=2,m={more};{data}\x1b\\", lay.cols, lay.rows);
        } else {
            let _ = write!(out, "\x1b_Gm={more};{data}\x1b\\");
        }
    }
}

#[cfg(unix)]
mod term {
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::os::unix::io::AsRawFd;

    /// The terminal in key-at-a-time mode on the alternate screen. Put back
    /// exactly as it was when dropped.
    pub struct Term {
        input: File,
        output: File,
        saved: libc::termios,
    }

    impl Term {
        pub fn open() -> std::io::Result<Term> {
            let input = OpenOptions::new().read(true).open("/dev/tty")?;
            let output = OpenOptions::new().write(true).open("/dev/tty")?;
            let fd = input.as_raw_fd();
            let saved = unsafe {
                let mut saved: libc::termios = std::mem::zeroed();
                if libc::tcgetattr(fd, &mut saved) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                let mut raw = saved;
                raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
                raw.c_iflag &= !(libc::IXON | libc::ICRNL);
                raw.c_cc[libc::VMIN] = 0;
                raw.c_cc[libc::VTIME] = 0;
                libc::tcsetattr(fd, libc::TCSANOW, &raw);
                let fl = libc::fcntl(fd, libc::F_GETFL);
                libc::fcntl(fd, libc::F_SETFL, fl | libc::O_NONBLOCK);
                saved
            };
            let mut t = Term { input, output, saved };
            // Alternate screen, no cursor, no wrapping, kitty keyboard
            // protocol (key releases) where the terminal has it.
            t.out(b"\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[2J\x1b[>3u")?;
            Ok(t)
        }

        pub fn out(&mut self, b: &[u8]) -> std::io::Result<()> {
            self.output.write_all(b)?;
            self.output.flush()
        }

        pub fn read(&mut self, buf: &mut Vec<u8>) {
            let mut chunk = [0u8; 512];
            while let Ok(n) = self.input.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
        }

        /// Sleep until a key arrives or `ms` pass.
        pub fn wait(&self, ms: i32) {
            let mut p = libc::pollfd { fd: self.input.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            unsafe {
                libc::poll(&mut p, 1, ms.max(0));
            }
        }
    }

    impl Drop for Term {
        fn drop(&mut self) {
            let _ = self.out(format!("\x1b[<u\x1b_Ga=d,d=I,i={},q=2\x1b\\\x1b[0m\x1b[?7h\x1b[?25h\x1b[?1049l", super::IMG).as_bytes());
            unsafe {
                let fd = self.input.as_raw_fd();
                let fl = libc::fcntl(fd, libc::F_GETFL);
                libc::fcntl(fd, libc::F_SETFL, fl & !libc::O_NONBLOCK);
                libc::tcsetattr(fd, libc::TCSANOW, &self.saved);
            }
        }
    }
}

#[cfg(unix)]
fn play(best: u32) -> std::io::Result<Game> {
    use input::{Act, Edge};
    let kitty_gfx = crate::terminal_caps::graphics() == crate::terminal_caps::Graphics::Kitty;
    let mut t = term::Term::open()?;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let mut g = Game::new(seed, true);
    let mut lay = Layout::now(kitty_gfx);
    let mut art = Art::new(lay.pw).ok_or_else(|| std::io::Error::other("window too small"))?;
    let frame_time = std::time::Duration::from_millis(33);
    let (mut inbuf, mut releases, mut duck_held) = (Vec::new(), false, false);
    let mut duck_until = Instant::now();
    let mut last = Instant::now();
    loop {
        t.read(&mut inbuf);
        let (evs, used) = input::parse(&inbuf);
        inbuf.drain(..used);
        for e in evs {
            releases |= e.edge == Edge::Release;
            match (e.act, e.edge) {
                (Act::Quit, Edge::Press) => return Ok(g),
                (Act::Jump, Edge::Press) => g.jump(),
                (Act::Jump, Edge::Release) => g.release_jump(),
                (Act::Slash, Edge::Press) => g.slash(),
                (Act::Star, Edge::Press) => g.throw(),
                (Act::Duck, Edge::Press | Edge::Repeat) => {
                    duck_held = true;
                    duck_until = Instant::now() + std::time::Duration::from_millis(550);
                }
                (Act::Duck, Edge::Release) => duck_held = false,
                (Act::Pause, Edge::Press) => g.toggle_pause(),
                _ => {}
            }
        }
        // Without key-up events, a held ↓ shows up as auto-repeat presses.
        g.duck = if releases { duck_held } else { Instant::now() < duck_until };

        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.05);
        last = now;
        if g.phase != Phase::Paused {
            g.step(dt);
        }

        let fresh = Layout::now(kitty_gfx);
        let mut frame = String::new();
        if fresh != lay {
            lay = fresh;
            art = Art::new(lay.pw).ok_or_else(|| std::io::Error::other("window too small"))?;
            frame.push_str(&format!("\x1b_Ga=d,d=I,i={IMG},q=2\x1b\\\x1b[2J"));
        }
        art.draw(&g);
        frame.push_str(&format!("\x1b[{};{}H\x1b[2K{}", lay.row0 - 1, lay.col0, hud(&g, best)));
        if lay.kitty {
            kitty(&art, &lay, &mut frame);
        } else {
            halfblock(&art, &lay, &mut frame);
        }
        frame.push_str(&format!("\x1b[{};{}H\x1b[2K{}", lay.row0 + lay.rows, lay.col0, footer(&g)));
        t.out(frame.as_bytes())?;

        let spent = now.elapsed();
        if spent < frame_time {
            t.wait((frame_time - spent).as_millis() as i32);
        }
    }
}

/// Play until Esc. Returns the exit code.
pub fn run() -> i32 {
    use crate::terminal_caps::{stdin_is_tty, stdout_is_tty};
    if !(stdin_is_tty() && stdout_is_tty()) {
        eprintln!("lyraline blade: needs an interactive terminal");
        return 1;
    }
    #[cfg(not(unix))]
    {
        eprintln!("lyraline blade: not on Windows yet, sorry");
        1
    }
    #[cfg(unix)]
    {
        let mut state = State::load();
        let mut g = match play(state.blade_best) {
            Ok(g) => g,
            Err(e) => {
                eprintln!("lyraline blade: {e}");
                return 1;
            }
        };
        // A run you quit in the middle of still counts.
        if matches!(g.phase, Phase::Run | Phase::Paused) && g.score > 0 {
            g.runs += 1;
            g.best = g.best.max(g.score);
            g.xp += g.run_xp();
        }
        if g.runs > 0 {
            let new_best = g.best > state.blade_best;
            state = State::load();
            state.blade_runs += g.runs;
            state.blade_best = state.blade_best.max(g.best);
            state.blade_best_combo = state.blade_best_combo.max(g.best_combo);
            state.xp += g.xp as u64;
            let today = crate::time::local(crate::time::now_secs()).date_key();
            state.daily.entry(today).or_default().xp += g.xp;
            state.save();
            let star = if new_best { "  new best!" } else { "" };
            println!(
                "\n  \x1b[38;2;255;143;184mKiko's frost blade\x1b[0m  best {}{star}  ·  best combo {}x  ·  \x1b[1m+{} XP\x1b[0m\n",
                state.blade_best, state.blade_best_combo, g.xp
            );
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_fits_the_window() {
        // Half-blocks: 120 columns wide, about 2.4 columns per row of pixels.
        let l = Layout::fit(false, 120, 40, (9.0, 18.0));
        assert_eq!((l.cols, l.rows, l.pw), (120, 25, 120));
        assert!(l.row0 >= 2 && l.row0 + l.rows < 40);
        // A short window shrinks the width to keep the shape.
        let l = Layout::fit(false, 200, 20, (9.0, 18.0));
        assert_eq!(l.rows, 17);
        assert!(l.cols < 200 && l.col0 > 1);
        // Kitty: the image covers whole cells, capped at 1280 pixels.
        let l = Layout::fit(true, 300, 90, (10.0, 20.0));
        assert_eq!(l.pw, 1280);
        assert!(l.rows <= 87);
    }

    #[test]
    fn halfblock_frame_has_one_line_per_row() {
        let lay = Layout::fit(false, 60, 30, (9.0, 18.0));
        let mut art = Art::new(lay.pw).unwrap();
        art.draw(&Game::new(1, false));
        let mut s = String::new();
        halfblock(&art, &lay, &mut s);
        assert_eq!(s.matches('▀').count(), lay.cols * lay.rows);
    }

    #[test]
    fn kitty_frame_is_chunked() {
        let lay = Layout::fit(true, 100, 40, (9.0, 18.0));
        let mut art = Art::new(lay.pw).unwrap();
        art.draw(&Game::new(1, false));
        let mut s = String::new();
        kitty(&art, &lay, &mut s);
        assert!(s.contains(&format!("a=T,f=100,i={IMG},p=1")));
        assert!(s.ends_with("\x1b\\"));
    }
}
