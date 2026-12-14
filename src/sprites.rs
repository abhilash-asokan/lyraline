//! Built-in pixel-art mascot. Each mood is a 16×16 head on a 20-wide canvas;
//! the 4 spare columns on the right hold the mood effect (heart, star, !, zZ).
//! Colors come from the active theme, so the mascot re-skins with it.

use crate::color::Rgb;
use crate::config::Theme;
use crate::graphics::Pixels;
use crate::rpg::Mood;

pub const WIDTH: usize = 20;
#[allow(dead_code)]
pub const HEIGHT: usize = 16;

const TOP: [&str; 8] = [
    "....KKKKKKKK....",
    "..KKHHHHHHHHKK..",
    ".KHHHHHHHHHHYYK.",
    "KHHHHHHHHHHHYYHK",
    "KHHHHHHHHHHHHHHK",
    "KHHhHHHHHHHHhHHK",
    "KHhSShHSSHhSShHK",
    "KHSSSSSSSSSSSSHK",
];

const BOTTOM: [&str; 4] = [
    "KHHsSSSSSSSSsHHK",
    "KHHKsSSSSSSsKHHK",
    "KHKCCKKssKKCCKHK",
    ".KCCCCCYYCCCCCK.",
];

fn face(m: Mood) -> [&'static str; 4] {
    match m {
        Mood::Idle => ["KHSKKKSSSSKKKSHK", "KHSEWESSSSEWESHK", "KHBEEESSSSEEEBHK", "KHSSSSSKKSSSSSHK"],
        Mood::Happy => ["KHSSKSSSSSSKSSHK", "KHSKSKSSSSKSKSHK", "KHBBSSSSSSSSBBHK", "KHSSSSKMMKSSSSHK"],
        Mood::Hyped => ["KHSSYSSSSSSYSSHK", "KHSYYYSSSSYYYSHK", "KHBSYSSSSSSYSBHK", "KHSSSSKMMKSSSSHK"],
        Mood::Shocked => ["KHSKKKSSSSKKKSHK", "KHSKWKSSSSKWKSHK", "KHSKKKSSSSKKKSHK", "KHSSSSSMMSSSSSHK"],
        Mood::Sleepy => ["KHSSSSSSSSSSSSHK", "KHSKKKSSSSKKKSHK", "KHBSSSSSSSSSSBHK", "KHSSSSSSKSSSSSHK"],
    }
}

/// Effect overlay for the 4 columns right of the head: (row, pattern).
fn effect(m: Mood) -> &'static [(usize, &'static str)] {
    match m {
        Mood::Idle => &[],
        Mood::Happy => &[(1, ".R.R"), (2, ".RRR"), (3, "..R.")],
        Mood::Hyped => &[(0, "..Y."), (1, ".YYY"), (2, "..Y."), (4, "Y...")],
        Mood::Shocked => &[(0, "..R."), (1, "..R."), (2, "..R."), (4, "..R."), (6, "D..."), (7, "D...")],
        Mood::Sleepy => &[(0, ".ZZZ"), (1, "..Z."), (2, ".ZZZ"), (4, "Z...")],
    }
}

fn color(c: char, t: &Theme) -> Option<Rgb> {
    let p = &t.colors;
    let hair = p.hair.unwrap_or(p.primary);
    Some(match c {
        'K' => p.outline,
        'H' => hair,
        'h' => hair.darken(0.3),
        'Y' => p.accent,
        'S' => p.skin,
        's' => p.skin.darken(0.15),
        'E' => p.eyes.unwrap_or(p.secondary),
        'W' => Rgb(255, 255, 255),
        'B' => p.blush.unwrap_or(p.skin.mix(p.primary, 0.45)),
        'M' => p.mouth.unwrap_or(p.danger),
        'C' => p.clothes.unwrap_or(p.secondary.darken(0.3)),
        'R' => p.danger,
        'D' => p.secondary,
        'Z' => p.text,
        _ => return None,
    })
}

pub fn render(m: Mood, t: &Theme) -> Pixels {
    let f = face(m);
    let rows: Vec<&str> = TOP.iter().chain(f.iter()).chain(BOTTOM.iter()).copied().collect();
    let mut px: Pixels = rows
        .iter()
        .map(|r| {
            let mut line: Vec<Option<Rgb>> = r.chars().map(|c| color(c, t)).collect();
            line.resize(WIDTH, None);
            line
        })
        .collect();
    for (row, pat) in effect(m) {
        for (i, c) in pat.chars().enumerate() {
            if let Some(col) = color(c, t) {
                px[*row][16 + i] = Some(col);
            }
        }
    }
    px
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_16_wide() {
        for r in TOP.iter().chain(BOTTOM.iter()) {
            assert_eq!(r.chars().count(), 16, "{r}");
        }
        for m in Mood::ALL {
            for r in face(m) {
                assert_eq!(r.chars().count(), 16, "{:?} {r}", m);
            }
            for (_, p) in effect(m) {
                assert_eq!(p.chars().count(), 4);
            }
        }
    }

    #[test]
    fn renders_every_mood() {
        let t = Theme::builtin("sakura-cyber").unwrap();
        for m in Mood::ALL {
            let px = render(m, &t);
            assert_eq!(px.len(), HEIGHT);
            assert!(px.iter().all(|r| r.len() == WIDTH));
        }
    }
}
