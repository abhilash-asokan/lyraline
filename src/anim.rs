//! One-line terminal animations, drawn straight to /dev/tty from inside the
//! prompt command (so the shell needs no changes): fireworks on a level-up,
//! a banner for achievements and quests, and now and then a little ambient
//! scene. Each runs on its own fresh line and takes about a second.

use crate::color::{Rgb, BOLD, RESET};
use crate::config::Theme;
use std::io::Write;
use std::time::Duration;

const FRAME: Duration = Duration::from_millis(55);

pub enum Event {
    LevelUp(u32),
    Achievement { name: String, desc: String },
    Quest(String),
    Ambient(u64),
}

/// Tiny deterministic RNG (xorshift), so frames don't need a crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

#[derive(Clone, Copy)]
struct Cell {
    ch: char,
    fg: Option<Rgb>,
    bold: bool,
}

const BLANK: Cell = Cell { ch: ' ', fg: None, bold: false };

struct Line(Vec<Cell>);

impl Line {
    fn new(w: usize) -> Line {
        Line(vec![BLANK; w])
    }

    fn put(&mut self, x: isize, ch: char, fg: Rgb, bold: bool) {
        if x >= 0 && (x as usize) < self.0.len() {
            self.0[x as usize] = Cell { ch, fg: Some(fg), bold };
        }
    }

    fn text(&mut self, x: isize, s: &str, fg: Rgb, bold: bool) {
        for (i, ch) in s.chars().enumerate() {
            self.put(x + i as isize, ch, fg, bold);
        }
    }

    fn render(&self) -> String {
        let mut s = String::from("\r");
        let mut last: Option<(Option<Rgb>, bool)> = None;
        for c in &self.0 {
            if last != Some((c.fg, c.bold)) {
                s += RESET;
                if c.bold {
                    s += BOLD;
                }
                if let Some(fg) = c.fg {
                    s += &fg.fg();
                }
                last = Some((c.fg, c.bold));
            }
            s.push(c.ch);
        }
        s + RESET + "\x1b[K"
    }
}

fn chars(s: &str) -> isize {
    s.chars().count() as isize
}

struct Stage<'a> {
    t: &'a Theme,
    w: usize,
    rng: Rng,
    frames: Vec<String>,
}

impl Stage<'_> {
    fn push(&mut self, l: &Line) {
        self.frames.push(l.render());
    }

    fn sparkle(&self, i: usize) -> Rgb {
        let p = &self.t.colors;
        let warm = p.warm.unwrap_or(p.accent);
        [p.primary, p.secondary, p.accent, warm, p.success][i % 5]
    }

    fn level_up(&mut self, lvl: u32) -> String {
        let p = self.t.colors.clone();
        let w = self.w as isize;
        let msg = format!(" ★ LEVEL UP! → LV {lvl} ★ ");
        let mid = w / 2;
        // Fireworks burst outward from the middle, then the banner settles in.
        for f in 0..14isize {
            let mut l = Line::new(self.w);
            let reach = (f + 1) * w / 24;
            for _ in 0..(6 + f as usize * 2) {
                let off = self.rng.below(reach.max(1) as usize) as isize;
                let x = if self.rng.below(2) == 0 { mid - off } else { mid + off };
                let ch = ['✦', '✧', '⋆', '·', '*'][self.rng.below(5)];
                let k = self.rng.below(5);
                let c = self.sparkle(k);
                l.put(x, ch, c, false);
            }
            if f >= 6 {
                let c = if f % 2 == 0 { p.accent } else { p.primary };
                l.text(mid - chars(&msg) / 2, &msg, c, true);
            }
            self.push(&l);
        }
        let mut l = Line::new(self.w);
        l.text(2, &msg, p.accent, true);
        l.render()
    }

    fn banner(&mut self, head: &str, body: &str, accent: Rgb) -> String {
        let p = self.t.colors.clone();
        let full = format!("{head}  {body}");
        let n = chars(&full);
        let w = self.w as isize;
        // Slide in from the right edge.
        for f in 0..=10isize {
            let x = 2 + (w - 2) * (10 - f) / 10;
            let mut l = Line::new(self.w);
            l.text(x, head, accent, true);
            l.text(x + chars(head) + 2, body, p.text, false);
            self.push(&l);
        }
        // A shine sweeps across the text.
        for f in 0..(n / 2 + 4) {
            let mut l = Line::new(self.w);
            l.text(2, head, accent, true);
            l.text(2 + chars(head) + 2, body, p.text, false);
            for k in 0..3 {
                let x = 2 + f * 2 - k;
                if x >= 2 && x < 2 + n {
                    let ch = full.chars().nth((x - 2) as usize).unwrap_or(' ');
                    l.put(x, ch, Rgb(255, 255, 255), true);
                }
            }
            self.push(&l);
        }
        let mut l = Line::new(self.w);
        l.text(2, head, accent, true);
        l.text(2 + chars(head) + 2, body, p.text, false);
        l.render()
    }

    fn shooting_star(&mut self) {
        let p = self.t.colors.clone();
        let trail = [p.text, p.accent, p.primary, p.primary.mix(p.void, 0.4), p.surface];
        let w = self.w as isize;
        let mut x = -2;
        while x < w + trail.len() as isize {
            let mut l = Line::new(self.w);
            l.put(x, '✦', Rgb(255, 255, 255), true);
            for (i, c) in trail.iter().enumerate() {
                l.put(x - 1 - i as isize * 2, '─', *c, false);
                l.put(x - 2 - i as isize * 2, '·', *c, false);
            }
            self.push(&l);
            x += 4;
        }
    }

    fn walk(&mut self, face: &str, says: &str) {
        let p = self.t.colors.clone();
        let w = self.w as isize;
        let n = chars(face);
        let stop = w / 3;
        let mut x = w;
        while x > stop {
            let mut l = Line::new(self.w);
            l.text(x, face, p.secondary, true);
            l.put(x + n + 1 + (x % 2), '·', p.muted, false);
            self.push(&l);
            x -= 3;
        }
        for i in 0..=chars(says) {
            let mut l = Line::new(self.w);
            l.text(stop, face, p.secondary, true);
            let shown: String = says.chars().take(i as usize).collect();
            l.text(stop + n + 2, &shown, p.text, false);
            self.push(&l);
        }
        for _ in 0..8 {
            let last = self.frames.last().cloned().unwrap_or_default();
            self.frames.push(last);
        }
    }

    fn lyra_wave(&mut self, says: &str) {
        let p = self.t.colors.clone();
        let poses = ["(・ω・)ノ", "(・ω・)ﾉ"];
        for x in (-8..=2).step_by(2) {
            let mut l = Line::new(self.w);
            l.text(x, poses[0], p.primary, true);
            self.push(&l);
        }
        for i in 0..=chars(says) + 10 {
            let mut l = Line::new(self.w);
            l.text(2, poses[(i / 3 % 2) as usize], p.primary, true);
            let shown: String = says.chars().take(i as usize).collect();
            l.text(13, &shown, p.text, false);
            self.push(&l);
        }
    }

    fn equalizer(&mut self) {
        let bars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let w = self.w.min(64);
        for f in 0..22usize {
            let mut l = Line::new(self.w);
            for x in 0..w {
                let phase = (x as f32 * 0.35 + f as f32 * 0.6).sin() * 0.5 + 0.5;
                let fade = 1.0 - ((f as f32 - 11.0).abs() / 11.0);
                let h = ((phase * fade) * 7.99) as usize;
                let c = self.sparkle(x / 8);
                l.put(2 + x as isize, bars[h], c, false);
            }
            self.push(&l);
        }
    }
}

const AMBIENT_LINES: &[&str] = &[
    "hey~ still here. drink some water?",
    "stretch break? I'll keep watch.",
    "you're doing great, senpai ✦",
    "*hums a synthwave tune*",
    "the neon looks good on you tonight.",
];

/// Play one event on a fresh line. Event banners stay on screen afterwards;
/// ambient scenes clean up after themselves.
pub fn play(ev: &Event, t: &Theme, companion: Option<&crate::companion::Companion>, seed: u64) -> std::io::Result<()> {
    let mut tty = std::fs::OpenOptions::new().write(true).open("/dev/tty")?;
    let w = crate::terminal_caps::width().clamp(30, 120) - 1;
    let mut st = Stage { t, w, rng: Rng(seed | 1), frames: Vec::new() };
    let p = t.colors.clone();
    let keep = match ev {
        Event::LevelUp(l) => Some(st.level_up(*l)),
        Event::Achievement { name, desc } => {
            Some(st.banner(&format!("ACHIEVEMENT UNLOCKED · {name}"), &format!("— {desc}"), p.accent))
        }
        Event::Quest(q) => {
            Some(st.banner("QUEST CLEAR ✔", &format!("{q} · +{}xp", crate::game::QUEST_XP), p.success))
        }
        Event::Ambient(s) => {
            let line = AMBIENT_LINES[(*s as usize / 7) % AMBIENT_LINES.len()];
            match s % 4 {
                0 => st.shooting_star(),
                1 => match companion {
                    Some(c) => st.walk(c.face, c.quip(crate::rpg::Mood::Idle, *s)),
                    None => st.lyra_wave(line),
                },
                2 => st.lyra_wave(line),
                _ => st.equalizer(),
            }
            None
        }
    };
    let mut out = String::from("\n\x1b[?25l");
    tty.write_all(out.as_bytes())?;
    for f in &st.frames {
        tty.write_all(f.as_bytes())?;
        tty.flush()?;
        std::thread::sleep(FRAME);
    }
    out = match keep {
        Some(k) => format!("{k}\n"),
        None => "\r\x1b[2K".into(),
    };
    out += "\x1b[?25h";
    tty.write_all(out.as_bytes())?;
    tty.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(t: &Theme) -> Stage<'_> {
        Stage { t, w: 60, rng: Rng(42), frames: Vec::new() }
    }

    #[test]
    fn frames_stay_on_one_line() {
        let t = Theme::builtin("miami-vice").unwrap();
        let mut st = stage(&t);
        st.level_up(7);
        st.banner("ACHIEVEMENT UNLOCKED · Night Owl", "— Push after midnight", t.colors.accent);
        st.shooting_star();
        st.walk("=^･ω･^=", "mrrp.");
        st.lyra_wave("hey~");
        st.equalizer();
        assert!(st.frames.len() > 60);
        for f in &st.frames {
            assert!(!f.contains('\n'));
            let visible = f.split('\x1b').count();
            assert!(visible > 0);
        }
    }

    #[test]
    fn line_never_exceeds_width() {
        let t = Theme::builtin("miami-vice").unwrap();
        let mut l = Line::new(10);
        l.text(-3, "hello world, this is long", t.colors.text, false);
        assert_eq!(l.0.len(), 10);
    }
}
