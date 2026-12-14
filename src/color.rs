use serde::{Deserialize, Deserializer};

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";

/// False when the user set NO_COLOR (https://no-color.org): then `fg`/`bg`
/// emit nothing. Bold, dim and cursor movement aren't colour, so they stay.
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| no_color_allows(std::env::var_os("NO_COLOR").as_deref()))
}

fn no_color_allows(v: Option<&std::ffi::OsStr>) -> bool {
    v.map_or(true, |v| v.is_empty())
}

/// One heatmap cell `w` wide: a colour block, or a shade glyph without colour.
pub fn heat_cell(c: Rgb, n: u32, max: u32, w: usize) -> String {
    if enabled() {
        return format!("{}{}", c.fg(), "█".repeat(w));
    }
    let f = n as f32 / max.max(1) as f32;
    let g = match () {
        _ if n == 0 => '·',
        _ if f < 0.34 => '░',
        _ if f < 0.67 => '▒',
        _ if f < 1.0 => '▓',
        _ => '█',
    };
    g.to_string().repeat(w)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn parse(s: &str) -> Option<Rgb> {
        let s = s.trim().trim_start_matches('#');
        if s.len() != 6 {
            return None;
        }
        let v = u32::from_str_radix(s, 16).ok()?;
        Some(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    }

    pub fn fg(self) -> String {
        if !enabled() {
            return String::new();
        }
        format!("\x1b[38;2;{};{};{}m", self.0, self.1, self.2)
    }

    pub fn bg(self) -> String {
        if !enabled() {
            return String::new();
        }
        format!("\x1b[48;2;{};{};{}m", self.0, self.1, self.2)
    }

    pub fn mix(self, o: Rgb, t: f32) -> Rgb {
        let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round().clamp(0.0, 255.0) as u8;
        Rgb(l(self.0, o.0), l(self.1, o.1), l(self.2, o.2))
    }

    pub fn darken(self, t: f32) -> Rgb {
        self.mix(Rgb(0, 0, 0), t)
    }

    pub fn lighten(self, t: f32) -> Rgb {
        self.mix(Rgb(255, 255, 255), t)
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Rgb::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("invalid hex color '{s}'")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_color_only_when_set_and_non_empty() {
        use std::ffi::OsStr;
        assert!(no_color_allows(None));
        assert!(no_color_allows(Some(OsStr::new(""))));
        assert!(!no_color_allows(Some(OsStr::new("1"))));
    }

    #[test]
    fn parses_hex() {
        assert_eq!(Rgb::parse("#FF79C6"), Some(Rgb(255, 121, 198)));
        assert_eq!(Rgb::parse("13111c"), Some(Rgb(0x13, 0x11, 0x1c)));
        assert_eq!(Rgb::parse("#123"), None);
    }

    #[test]
    fn mixes() {
        assert_eq!(Rgb(0, 0, 0).mix(Rgb(200, 100, 50), 0.5), Rgb(100, 50, 25));
    }
}
