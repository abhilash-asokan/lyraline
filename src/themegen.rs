//! `lyraline theme new`: a whole theme from two or three colours.

use crate::color::Rgb;

const WHITE: Rgb = Rgb(255, 255, 255);
const BLACK: Rgb = Rgb(0, 0, 0);

fn luma(c: Rgb) -> f32 {
    0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32
}

/// Theme TOML derived from the chosen colours: dark tinted backgrounds,
/// readable text, and Lyra recoloured to match.
pub fn generate(name: &str, primary: Rgb, secondary: Rgb, accent: Option<Rgb>) -> String {
    // Accent defaults to a warm gold nudged toward the primary.
    let accent = accent.unwrap_or(Rgb(255, 211, 25).mix(primary, 0.15));
    let void = primary.mix(BLACK, 0.9).mix(Rgb(8, 6, 20), 0.5);
    let surface = void.mix(primary, 0.14).lighten(0.06);
    let text = WHITE.mix(primary, 0.06);
    let muted = text.mix(void, 0.45);
    let success = Rgb(80, 250, 123).mix(secondary, 0.2);
    let danger = Rgb(255, 85, 85).mix(primary, 0.12);
    let warm = accent.mix(primary, 0.5);
    let hair = primary.lighten(0.25);
    let hair2 = primary.mix(secondary, 0.35).darken(0.25);
    // Keep her clothes readable against the dark background.
    let clothes = if luma(secondary) < 70.0 { secondary.lighten(0.3) } else { secondary.darken(0.25) };
    let fields = [
        ("void", void),
        ("surface", surface),
        ("text", text),
        ("muted", muted),
        ("primary", primary),
        ("secondary", secondary),
        ("accent", accent),
        ("success", success),
        ("danger", danger),
        ("skin", Rgb(255, 233, 220)),
        ("outline", void.darken(0.35)),
        ("hair", hair),
        ("hair2", hair2),
        ("eyes", secondary),
        ("mouth", primary.darken(0.35)),
        ("blush", primary.mix(Rgb(255, 233, 220), 0.45)),
        ("clothes", clothes),
        ("warm", warm),
    ];
    let mut s = format!(
        "name = \"{name}\"\ndescription = \"Custom: {} and {}\"\n\n[colors]\n",
        primary.hex(),
        secondary.hex()
    );
    for (k, v) in fields {
        s += &format!("{k:<9} = \"{}\"\n", v.hex());
    }
    s
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 32 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Theme;

    #[test]
    fn generated_theme_parses_and_is_dark() {
        let src = generate("mine", Rgb(0x9b, 0x5d, 0xe5), Rgb(0x00, 0xf5, 0xd4), None);
        let t = Theme::parse(&src).unwrap();
        assert_eq!(t.name, "mine");
        assert!(luma(t.colors.void) < 30.0);
        assert!(luma(t.colors.text) > 200.0);
        assert!(t.colors.hair.is_some() && t.colors.warm.is_some());
    }

    #[test]
    fn names() {
        assert!(valid_name("neon-forest_2"));
        assert!(!valid_name("../evil"));
        assert!(!valid_name(""));
    }
}
