//! `lyraline setup-terminal <term>`: theme-matched config snippets.

use crate::color::Rgb;
use crate::config::{config_dir, home_dir, Theme};
use std::path::PathBuf;

pub const SHADER: &str = include_str!("../assets/shaders/cyber-bloom.glsl");
const FONT: &str = "Terminess Nerd Font";
const FONT_SIZE: u32 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Terminal {
    Ghostty,
    Wezterm,
    Kitty,
    Iterm2,
    Warp,
}

/// 16-color ANSI palette derived from the theme: normal 0–7, bright 8–15.
pub fn ansi16(t: &Theme) -> [Rgb; 16] {
    let p = &t.colors;
    let normal = [
        p.void.lighten(0.08),
        p.danger,
        p.success,
        p.accent,
        p.secondary.mix(p.primary, 0.5),
        p.primary,
        p.secondary,
        p.text.darken(0.1),
    ];
    let mut out = [Rgb(0, 0, 0); 16];
    for i in 0..8 {
        out[i] = normal[i];
        out[i + 8] = if i == 0 { p.muted } else { normal[i].lighten(0.2) };
    }
    out
}

const NAMES: [&str; 8] = ["black", "red", "green", "yellow", "blue", "magenta", "cyan", "white"];

fn shader_path() -> PathBuf {
    config_dir().join("shaders").join("cyber-bloom.glsl")
}

pub fn snippet(term: Terminal, t: &Theme) -> String {
    let p = &t.colors;
    let a = ansi16(t);
    match term {
        Terminal::Ghostty => {
            let pal: String = a.iter().enumerate().map(|(i, c)| format!("palette = {i}={}\n", c.hex())).collect();
            format!(
                "# LyraLine · {name} for Ghostty\n\
                 font-family = \"{FONT}\"\nfont-size = {FONT_SIZE}\n\
                 background = {bg}\nforeground = {fg}\n\
                 cursor-color = {cur}\nselection-background = {sel}\n\
                 background-opacity = 0.88\nbackground-blur = 20\n\
                 macos-titlebar-style = transparent\n\
                 window-padding-x = 14\nwindow-padding-y = 10\n\
                 {pal}\
                 # Neon bloom + scanlines (write it with --write):\n\
                 custom-shader = {shader}\n\
                 # Pixel-art wallpaper (Ghostty 1.2+):\n\
                 # background-image = ~/Pictures/pixel-city.png\n",
                name = t.name,
                bg = p.void.hex(),
                fg = p.text.hex(),
                cur = p.primary.hex(),
                sel = p.surface.hex(),
                shader = shader_path().display()
            )
        }
        Terminal::Kitty => {
            let pal: String = a.iter().enumerate().map(|(i, c)| format!("color{i} {}\n", c.hex())).collect();
            format!(
                "# LyraLine · {name} for Kitty\n\
                 font_family {FONT}\nfont_size {FONT_SIZE}\n\
                 background {bg}\nforeground {fg}\ncursor {cur}\nselection_background {sel}\n\
                 background_opacity 0.88\nbackground_blur 20\n\
                 macos_titlebar_color background\nwindow_padding_width 12\n{pal}",
                name = t.name,
                bg = p.void.hex(),
                fg = p.text.hex(),
                cur = p.primary.hex(),
                sel = p.surface.hex()
            )
        }
        Terminal::Wezterm => {
            let list = |r: std::ops::Range<usize>| a[r].iter().map(|c| format!("'{}'", c.hex())).collect::<Vec<_>>().join(", ");
            format!(
                "-- LyraLine · {name} for WezTerm (~/.wezterm.lua)\n\
                 local wezterm = require 'wezterm'\n\
                 local config = wezterm.config_builder()\n\
                 config.font = wezterm.font '{FONT}'\n\
                 config.font_size = {FONT_SIZE}\n\
                 config.window_background_opacity = 0.88\n\
                 config.macos_window_background_blur = 20\n\
                 config.window_decorations = 'RESIZE'\n\
                 config.enable_kitty_graphics = true\n\
                 config.colors = {{\n  background = '{bg}',\n  foreground = '{fg}',\n  cursor_bg = '{cur}',\n  selection_bg = '{sel}',\n  ansi = {{ {n} }},\n  brights = {{ {b} }},\n}}\n\
                 return config\n",
                name = t.name,
                bg = p.void.hex(),
                fg = p.text.hex(),
                cur = p.primary.hex(),
                sel = p.surface.hex(),
                n = list(0..8),
                b = list(8..16)
            )
        }
        Terminal::Warp => {
            let block = |off: usize| {
                NAMES.iter().enumerate().map(|(i, n)| format!("    {n}: '{}'\n", a[off + i].hex())).collect::<String>()
            };
            format!(
                "# LyraLine · {name} for Warp (~/.warp/themes/lyraline-{name}.yaml)\n\
                 # Also enable: Settings → Appearance → Prompt → \"Shell prompt (PS1)\"\n\
                 name: LyraLine {name}\naccent: '{acc}'\nbackground: '{bg}'\nforeground: '{fg}'\ndetails: darker\n\
                 terminal_colors:\n  normal:\n{n}  bright:\n{b}",
                name = t.name,
                acc = p.primary.hex(),
                bg = p.void.hex(),
                fg = p.text.hex(),
                n = block(0),
                b = block(8)
            )
        }
        Terminal::Iterm2 => {
            let color = |c: Rgb| {
                serde_json::json!({
                    "Red Component": c.0 as f64 / 255.0,
                    "Green Component": c.1 as f64 / 255.0,
                    "Blue Component": c.2 as f64 / 255.0,
                    "Color Space": "sRGB"
                })
            };
            let mut prof = serde_json::json!({
                "Name": format!("LyraLine {}", t.name),
                "Guid": format!("lyraline-{}", t.name),
                "Normal Font": format!("TerminessNF-Regular {FONT_SIZE}"),
                "Background Color": color(p.void),
                "Foreground Color": color(p.text),
                "Cursor Color": color(p.primary),
                "Selection Color": color(p.surface),
                "Transparency": 0.12,
                "Blur": true,
                "Blur Radius": 20,
            });
            for (i, c) in a.iter().enumerate() {
                prof[format!("Ansi {i} Color")] = color(*c);
            }
            serde_json::to_string_pretty(&serde_json::json!({ "Profiles": [prof] })).unwrap_or_default() + "\n"
        }
    }
}

/// Where `--write` puts the file. Files that would edit the user's own
/// terminal config go under ~/.config/lyraline/terminal and get included.
pub fn target(term: Terminal, t: &Theme) -> PathBuf {
    match term {
        Terminal::Ghostty => config_dir().join("terminal/ghostty.conf"),
        Terminal::Kitty => config_dir().join("terminal/kitty.conf"),
        Terminal::Wezterm => config_dir().join("terminal/wezterm.lua"),
        Terminal::Warp => home_dir().join(format!(".warp/themes/lyraline-{}.yaml", t.name)),
        Terminal::Iterm2 => home_dir().join("Library/Application Support/iTerm2/DynamicProfiles/lyraline.json"),
    }
}

pub fn next_step(term: Terminal, path: &std::path::Path) -> String {
    match term {
        Terminal::Ghostty => format!("Add to ~/.config/ghostty/config:\n  config-file = {}", path.display()),
        Terminal::Kitty => format!("Add to ~/.config/kitty/kitty.conf:\n  include {}", path.display()),
        Terminal::Wezterm => format!("In ~/.wezterm.lua:  return dofile('{}')", path.display()),
        Terminal::Warp => "Pick it in Warp → Settings → Appearance → Themes, and enable the PS1 prompt.".into(),
        Terminal::Iterm2 => "Pick the profile in iTerm2 → Settings → Profiles (loads automatically).".into(),
    }
}

pub fn write(term: Terminal, t: &Theme) -> std::io::Result<Vec<PathBuf>> {
    let mut written = Vec::new();
    let path = target(term, t);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let body = match term {
        Terminal::Warp => snippet(term, t).lines().skip(2).collect::<Vec<_>>().join("\n") + "\n",
        _ => snippet(term, t),
    };
    std::fs::write(&path, body)?;
    written.push(path);
    if term == Terminal::Ghostty {
        let sp = shader_path();
        if let Some(d) = sp.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&sp, SHADER)?;
        written.push(sp);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_terminal_renders() {
        let t = Theme::builtin("sakura-cyber").unwrap();
        for term in [Terminal::Ghostty, Terminal::Wezterm, Terminal::Kitty, Terminal::Iterm2, Terminal::Warp] {
            let s = snippet(term, &t);
            assert!(s.contains("#13111C") || s.contains("0.07"), "{term:?}");
        }
        let json: serde_json::Value = serde_json::from_str(&snippet(Terminal::Iterm2, &t)).unwrap();
        assert!(json["Profiles"][0]["Ansi 15 Color"].is_object());
    }
}
