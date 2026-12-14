//! Lyra's sidekicks: tiny pixel-art companions with their own voices.
//! Each is a 12×10 grid of palette letters, so it re-skins with the theme.

use crate::color::Rgb;
use crate::config::Theme;
use crate::graphics::Pixels;
use crate::rpg::Mood;

pub struct Companion {
    pub id: &'static str,
    pub name: &'static str,
    pub face: &'static str,
    pub blurb: &'static str,
    art: [&'static str; 10],
    quips: [&'static [&'static str]; 5],
}

/// Palette letters: `.` empty, `o` outline, `1` primary, `2` secondary,
/// `3` accent, `a` warm, `w` white, `k` void, `p` blush.
pub const ALL: &[Companion] = &[
    Companion {
        id: "byte",
        name: "Byte",
        face: "=^･ω･^=",
        blurb: "a sarcastic cyber-cat who naps on your keyboard",
        art: [
            ".o........o.",
            "o1o......o1o",
            "o11oooooo11o",
            "o1111111111o",
            "o1w21111w21o",
            "o1221111221o",
            "o11111pp111o",
            ".o11111111o.",
            "..o1oooo1o..",
            "...o....o...",
        ],
        quips: [
            &["mrrp. wake me if it compiles.", "*stares at the cursor*", "your keyboard is warm. mine now."],
            &["acceptable work, human.", "purr. fine. that was good.", "I'd give that commit a slow blink."],
            &["the combo! the COMBO! *zoomies*", "okay that was actually impressive", "MRAOW. keep going."],
            &["*knocks your build off the table*", "hiss. read the error.", "not my fault. probably yours."],
            &["zzz… *tail flick*", "it's night. cats rule now.", "come to bed. or feed me."],
        ],
    },
    Companion {
        id: "pixel",
        name: "Pixel",
        face: "[•‿•]",
        blurb: "an upbeat little drone that beeps at good news",
        art: [
            "......3.....",
            "......o.....",
            "..oooooooo..",
            ".o22222222o.",
            "o22kkkkkk22o",
            "o2kk3kk3kk2o",
            "o22kkkkkk22o",
            ".o22222222o.",
            "..oo....oo..",
            ".pppp..pppp.",
        ],
        quips: [
            &["beep. systems nominal.", "scanning… you look productive!", "standing by, captain!"],
            &["BEEP BOOP! that's a success!", "logging that as a win ✓", "happy whirring noises"],
            &["OVERCLOCKING!! WHEEE", "combo telemetry off the charts!", "boost thrusters engaged!"],
            &["error detected! but we got this", "rerouting… try again?", "bzzt. ouch. retrying hope."],
            &["low power mode… zz… beep", "battery at 3%. you too?", "night shift engaged."],
        ],
    },
    Companion {
        id: "kit",
        name: "Kit",
        face: "(◕ᴥ◕)",
        blurb: "a calm fox spirit who has seen a lot of stack traces",
        art: [
            ".o........o.",
            "oao......oao",
            "oaaooooooaao",
            "oaaaaaaaaaao",
            "oakwaaaakwao",
            "oaaaawwaaaao",
            ".oawwwwwwao.",
            "..owwkkwwo..",
            "...owwwwo...",
            "....oooo....",
        ],
        quips: [
            &["the terminal is quiet. listen.", "patience is also a feature.", "a calm mind writes clean code."],
            &["well done. the code is pleased.", "a good change, gently made.", "small steps, steady path."],
            &["the river runs fast today.", "you are in the flow. stay there.", "even the old foxes are impressed."],
            &["every error is a teacher.", "breathe. then read the trace.", "the bug fears your patience."],
            &["the moon is up. rest soon.", "tomorrow's you will thank you.", "quiet hours, quiet commits."],
        ],
    },
];

pub fn find(id: &str) -> Option<&'static Companion> {
    ALL.iter().find(|c| c.id == id)
}

fn mood_index(m: Mood) -> usize {
    match m {
        Mood::Idle => 0,
        Mood::Happy => 1,
        Mood::Hyped => 2,
        Mood::Shocked => 3,
        Mood::Sleepy => 4,
    }
}

impl Companion {
    pub fn quip(&self, mood: Mood, seed: u64) -> &'static str {
        let q = self.quips[mood_index(mood)];
        q[(seed % q.len() as u64) as usize]
    }

    pub fn pixels(&self, t: &Theme) -> Pixels {
        let p = &t.colors;
        let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
        let ink = |c: char| -> Option<Rgb> {
            Some(match c {
                'o' => p.outline,
                '1' => p.primary,
                '2' => p.secondary,
                '3' => p.accent,
                'a' => warm,
                'w' => Rgb(255, 255, 255).mix(p.text, 0.2),
                'k' => p.void,
                'p' => p.blush.unwrap_or(p.primary.mix(p.text, 0.4)),
                _ => return None,
            })
        };
        self.art.iter().map(|row| row.chars().map(ink).collect()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_is_rectangular() {
        for c in ALL {
            for row in c.art {
                assert_eq!(row.chars().count(), 12, "{}: {row}", c.id);
            }
        }
    }

    #[test]
    fn every_companion_draws() {
        let t = Theme::builtin("tokyo-neon").unwrap();
        for c in ALL {
            let px = c.pixels(&t);
            assert_eq!(px.len(), 10);
            assert!(px.iter().flatten().filter(|p| p.is_some()).count() > 40, "{}", c.id);
            assert!(!c.quip(Mood::Happy, 7).is_empty());
        }
    }
}
