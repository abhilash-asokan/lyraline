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
use sim::{Game, Phase};
use std::path::Path;
use std::time::Instant;

/// Kitty image id for the game's frames.
const IMG: u32 = 7362;

/// Render one demo frame to a PNG, `width` pixels wide and a quarter as tall:
/// `meters` along the course.
pub fn still(out: &Path, meters: u32, width: u32) -> std::io::Result<()> {
    let mut art = Art::new(width / PIX, width / 4 / PIX).ok_or_else(|| std::io::Error::other("bad size"))?;
    let mut g = Game::new(11, true);
    g.set_view(art.vw);
    g.start();
    g.cam = meters as f32 * 20.0;
    for _ in 0..150 {
        g.autopilot();
        g.step(1.0 / 30.0);
    }
    // Catch Kiko mid-swing.
    g.slash();
    g.step(0.09);
    art.draw(&g);
    std::fs::write(out, art.png_scaled(false, PIX))
}

/// How long drawing and encoding a frame takes, in ms.
pub fn bench(width: u32) -> (f64, f64, usize) {
    let mut art = Art::new(width, width / 5).expect("size");
    let mut g = Game::new(5, true);
    g.set_view(art.vw);
    g.start();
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

/// How frames reach the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Kitty,
    Iterm,
    Blocks,
}

impl Mode {
    fn detect() -> Mode {
        use crate::terminal_caps::{graphics, Graphics};
        let warp = std::env::var("TERM_PROGRAM").is_ok_and(|t| t == "WarpTerminal");
        let forced = std::env::var("LYRALINE_GRAPHICS").is_ok_and(|v| !v.is_empty());
        match graphics() {
            Graphics::Kitty => Mode::Kitty,
            Graphics::Iterm => Mode::Iterm,
            // Warp shows iTerm2-style inline images.
            Graphics::HalfBlock if warp && !forced => Mode::Iterm,
            Graphics::HalfBlock => Mode::Blocks,
        }
    }
}

/// Text rows the picture takes: about 235 px at usual font sizes.
const IMG_ROWS: usize = 13;
/// Half-blocks get a little more height, they have so few pixels.
const BLOCK_ROWS: usize = 15;
/// Images are drawn at most this many pixels tall; the terminal scales them.
const MAX_PX_H: f32 = 260.0;
/// Each art pixel becomes a PIX × PIX block on screen: a little chunky, so
/// Kiko reads as a pixel-art character rather than a smooth drawing.
const PIX: u32 = 3;

/// The game's block under the prompt: a HUD line, the picture, a hint line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Layout {
    mode: Mode,
    cols: usize,
    rows: usize,
    pw: u32,
    ph: u32,
}

impl Layout {
    fn now(mode: Mode) -> Layout {
        use crate::terminal_caps::{cell_px, height, width};
        Layout::fit(mode, width().max(20), height().max(8), cell_px().unwrap_or((9.0, 18.0)))
    }

    fn fit(mode: Mode, tc: usize, tr: usize, (cw, ch): (f32, f32)) -> Layout {
        let want = if mode == Mode::Blocks { BLOCK_ROWS } else { IMG_ROWS };
        let rows = want.min(tr.saturating_sub(3)).max(4);
        // Always the full width of the window.
        let cols = tc;
        if mode == Mode::Blocks {
            return Layout { mode, cols, rows, pw: cols as u32, ph: (rows * 2) as u32 };
        }
        let cell_h = rows as f32 * ch;
        let ph = cell_h.min(MAX_PX_H);
        let pw = cols as f32 * cw * ph / cell_h;
        // The art is drawn small and blown up by PIX when it's sent.
        let (pw, ph) = ((pw / PIX as f32).round() as u32, (ph / PIX as f32).round() as u32);
        Layout { mode, cols, rows, pw, ph }
    }

    /// Lines the whole block takes.
    fn lines(&self) -> usize {
        self.rows + 2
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
    let hearts: String = (0..sim::MAX_HP).map(|i| if i < g.hp { '♥' } else { '♡' }).collect();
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
fn halfblock(art: &Art, lay: &Layout, row0: usize, out: &mut String) {
    use std::fmt::Write;
    let h = art.height();
    for r in 0..lay.rows {
        let _ = write!(out, "\x1b[{};1H", row0 + r);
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
fn kitty(art: &Art, lay: &Layout, row0: usize, out: &mut String) {
    use base64::Engine;
    use std::fmt::Write;
    let b64 = base64::engine::general_purpose::STANDARD.encode(art.png_scaled(true, PIX));
    let _ = write!(out, "\x1b[{row0};1H");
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

/// The frame as an iTerm2 inline image (iTerm2, Warp), drawn over the last one.
fn iterm(art: &Art, lay: &Layout, row0: usize, out: &mut String) {
    use base64::Engine;
    use std::fmt::Write;
    let png = art.png_scaled(true, PIX);
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
    let _ = write!(
        out,
        "\x1b[{row0};1H\x1b]1337;File=inline=1;size={};width={};height={};preserveAspectRatio=0;doNotMoveCursor=1:{b64}\x07",
        png.len(),
        lay.cols,
        lay.rows
    );
}

#[cfg(unix)]
mod term {
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Write};
    use std::os::unix::io::AsRawFd;

    /// The terminal in key-at-a-time mode, the game drawn in place under the
    /// prompt. Put back exactly as it was when dropped.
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
            // No cursor, no wrapping, kitty keyboard protocol (key releases)
            // where the terminal has it.
            t.out(b"\x1b[?25l\x1b[?7l\x1b[>3u")?;
            Ok(t)
        }

        /// Make room for `lines` lines under the prompt, scrolling if need
        /// be, and return the row they start on.
        pub fn reserve(&mut self, lines: usize, screen_rows: usize) -> std::io::Result<usize> {
            self.out(format!("\r{}\x1b[{lines}A", "\n".repeat(lines)).as_bytes())?;
            Ok(self.cursor_row().unwrap_or(screen_rows.saturating_sub(lines)).max(1))
        }

        /// Ask the terminal where the cursor is.
        fn cursor_row(&mut self) -> Option<usize> {
            self.out(b"\x1b[6n").ok()?;
            let until = std::time::Instant::now() + std::time::Duration::from_millis(400);
            let mut buf = Vec::new();
            while std::time::Instant::now() < until {
                self.wait(50);
                self.read(&mut buf);
                let s = String::from_utf8_lossy(&buf);
                if let Some(end) = s.find('R') {
                    let start = s[..end].rfind("\x1b[")?;
                    return s[start + 2..end].split(';').next()?.parse().ok();
                }
            }
            None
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

        /// Sleep `ms`. (poll() can't wait on /dev/tty on macOS, and 33 ms
        /// is too short for anyone to notice a key waiting.)
        pub fn wait(&self, ms: i32) {
            std::thread::sleep(std::time::Duration::from_millis(ms.max(0) as u64));
        }
    }

    impl Drop for Term {
        fn drop(&mut self) {
            let _ = self.out(b"\x1b[<u\x1b[0m\x1b[?7h\x1b[?25h");
            unsafe {
                let fd = self.input.as_raw_fd();
                let fl = libc::fcntl(fd, libc::F_GETFL);
                libc::fcntl(fd, libc::F_SETFL, fl & !libc::O_NONBLOCK);
                libc::tcsetattr(fd, libc::TCSANOW, &self.saved);
            }
        }
    }
}

/// Wipe the block (and its image) from `top` down.
fn wipe(mode: Mode, top: usize) -> String {
    let mut s = format!("\x1b[{top};1H\x1b[J");
    if mode == Mode::Kitty {
        s.push_str(&format!("\x1b_Ga=d,d=I,i={IMG},q=2\x1b\\"));
    }
    s
}

#[cfg(unix)]
fn play(best: u32) -> std::io::Result<(Game, String)> {
    use input::{Act, Edge};
    let mode = Mode::detect();
    let mut t = term::Term::open()?;
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1);
    let mut g = Game::new(seed, true);
    let mut lay = Layout::now(mode);
    let screen_rows = || crate::terminal_caps::height().max(8);
    let mut top = t.reserve(lay.lines(), screen_rows())?;
    let mut art = Art::new(lay.pw, lay.ph).ok_or_else(|| std::io::Error::other("window too small"))?;
    g.set_view(art.vw);
    let frame_time = std::time::Duration::from_millis(33);
    let (mut inbuf, mut releases, mut duck_held) = (Vec::new(), false, false);
    let mut duck_until = Instant::now();
    let mut last = Instant::now();
    let quit = |t: &mut term::Term, top: usize| -> std::io::Result<()> { t.out(wipe(mode, top).as_bytes()) };
    loop {
        t.read(&mut inbuf);
        let (evs, used) = input::parse(&inbuf);
        inbuf.drain(..used);
        for e in evs {
            releases |= e.edge == Edge::Release;
            match (e.act, e.edge) {
                (Act::Quit, Edge::Press) => {
                    quit(&mut t, top)?;
                    return Ok((g, format!("\x1b[{top};1H")));
                }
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

        let mut frame = String::new();
        let fresh = Layout::now(mode);
        if fresh != lay {
            frame.push_str(&wipe(mode, top));
            lay = fresh;
            top = top.min(screen_rows().saturating_sub(lay.lines()) + 1).max(1);
            art = Art::new(lay.pw, lay.ph).ok_or_else(|| std::io::Error::other("window too small"))?;
            g.set_view(art.vw);
        }
        art.draw(&g);
        frame.push_str(&format!("\x1b[{top};1H\x1b[2K{}", hud(&g, best)));
        match lay.mode {
            Mode::Kitty => kitty(&art, &lay, top + 1, &mut frame),
            Mode::Iterm => iterm(&art, &lay, top + 1, &mut frame),
            Mode::Blocks => halfblock(&art, &lay, top + 1, &mut frame),
        }
        frame.push_str(&format!("\x1b[{};1H\x1b[2K{}", top + 1 + lay.rows, footer(&g)));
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
        let (mut g, home) = match play(state.blade_best) {
            Ok(r) => r,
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
                "{home}🗡️  \x1b[38;2;255;143;184mKiko's frost blade\x1b[0m  best {}{star}  ·  best combo {}x  ·  \x1b[1m+{} XP\x1b[0m",
                state.blade_best, state.blade_best_combo, g.xp
            );
        } else {
            print!("{home}");
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_is_a_short_strip() {
        // Images: 13 rows tall, drawn at most 260 px high, full width.
        let l = Layout::fit(Mode::Kitty, 120, 40, (9.0, 18.0));
        assert_eq!((l.cols, l.rows, l.ph), (120, 13, 78));
        assert_eq!(l.pw, 360);
        assert_eq!(l.lines(), 15);
        // Retina-size cells are scaled down to 260 px.
        let l = Layout::fit(Mode::Iterm, 100, 40, (18.0, 36.0));
        assert_eq!(l.ph, 87);
        // Even a very wide window is filled edge to edge.
        let l = Layout::fit(Mode::Kitty, 400, 40, (9.0, 18.0));
        assert_eq!(l.cols, 400);
        // A tiny window still leaves the HUD and hint lines.
        let l = Layout::fit(Mode::Blocks, 80, 10, (9.0, 18.0));
        assert_eq!(l.rows, 7);
    }

    #[test]
    fn halfblock_frame_has_one_line_per_row() {
        let lay = Layout::fit(Mode::Blocks, 60, 30, (9.0, 18.0));
        let mut art = Art::new(lay.pw, lay.ph).unwrap();
        art.draw(&Game::new(1, false));
        let mut s = String::new();
        halfblock(&art, &lay, 5, &mut s);
        assert_eq!(s.matches('▀').count(), lay.cols * lay.rows);
        assert!(s.starts_with("\x1b[5;1H"));
    }

    #[test]
    fn image_frames_are_well_formed() {
        let lay = Layout::fit(Mode::Kitty, 100, 40, (9.0, 18.0));
        let mut art = Art::new(lay.pw, lay.ph).unwrap();
        art.draw(&Game::new(1, false));
        let mut s = String::new();
        kitty(&art, &lay, 3, &mut s);
        assert!(s.contains(&format!("a=T,f=100,i={IMG},p=1")));
        assert!(s.ends_with("\x1b\\"));
        let mut s = String::new();
        iterm(&art, &lay, 3, &mut s);
        assert!(s.starts_with("\x1b[3;1H\x1b]1337;File=inline=1;"));
        assert!(s.ends_with('\x07'));
    }
}
