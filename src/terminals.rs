//! `lyraline setup-terminal <term>`: theme-matched config snippets.

use crate::color::Rgb;
use crate::config::{config_dir, home_dir, Theme};
use std::path::PathBuf;

const SHADER: &str = include_str!("../assets/shaders/synthwave.glsl");
const FONT: &str = "Terminess Nerd Font";
const FONT_SIZE: u32 = 17;
/// Extra line spacing so the prompt and splash breathe.
const LINE_HEIGHT: f32 = 1.15;
/// Wallpaper size; terminals scale it to the window.
const BG_SIZE: (u32, u32) = (2560, 1600);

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
    config_dir().join("shaders").join("synthwave.glsl")
}

/// Where the theme's wallpaper is written.
pub fn background_path(t: &Theme) -> PathBuf {
    config_dir().join("backgrounds").join(format!("{}.png", t.name))
}

fn vec3(c: Rgb) -> String {
    format!("{:.3}, {:.3}, {:.3}", c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0)
}

/// The synthwave shader with the theme's colours filled in.
pub fn shader(t: &Theme) -> String {
    let p = &t.colors;
    let warm = p.warm.unwrap_or(p.accent.mix(p.primary, 0.5));
    let purple = p.hair2.unwrap_or(p.primary.mix(p.surface, 0.6));
    SHADER
        .replace("@BG@", &vec3(p.void))
        .replace("@NIGHT@", &vec3(p.void.darken(0.55)))
        .replace("@PURPLE@", &vec3(purple))
        .replace("@PINK@", &vec3(p.primary))
        .replace("@WARM@", &vec3(warm))
        .replace("@GOLD@", &vec3(p.accent))
        .replace("@CYAN@", &vec3(p.secondary))
        .replace("@DIM@", "0.42")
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
                 adjust-cell-height = {lh}%\n\
                 {pal}\
                 # Animated synthwave sunset behind the text (write it with --write):\n\
                 custom-shader = {shader}\n\
                 custom-shader-animation = always\n\
                 # Prefer a still picture (lighter on battery)? Comment the two lines\n\
                 # above and use these instead (Ghostty 1.2+):\n\
                 # background-image = {bgimg}\n\
                 # background-image-opacity = 0.35\n\
                 # background-image-fit = cover\n",
                lh = ((LINE_HEIGHT - 1.0) * 100.0).round(),
                bgimg = background_path(t).display(),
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
                 macos_titlebar_color background\nwindow_padding_width 12\n\
                 modify_font cell_height {lh}%\n\
                 background_image {bgimg}\nbackground_image_layout cscaled\nbackground_tint 0.7\n{pal}",
                lh = (LINE_HEIGHT * 100.0).round(),
                bgimg = background_path(t).display(),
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
                 config.line_height = {LINE_HEIGHT}\n\
                 config.background = {{\n  {{ source = {{ File = '{bgimg}' }}, width = 'Cover', height = 'Cover',\n    horizontal_align = 'Center', vertical_align = 'Middle', hsb = {{ brightness = 0.35 }} }},\n}}\n\
                 config.colors = {{\n  background = '{bg}',\n  foreground = '{fg}',\n  cursor_bg = '{cur}',\n  selection_bg = '{sel}',\n  ansi = {{ {n} }},\n  brights = {{ {b} }},\n}}\n\
                 return config\n",
                name = t.name,
                bg = p.void.hex(),
                fg = p.text.hex(),
                cur = p.primary.hex(),
                sel = p.surface.hex(),
                n = list(0..8),
                b = list(8..16),
                bgimg = background_path(t).display()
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
                 background_image:\n  path: lyraline-{name}.png\n  opacity: 45\n\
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
                "Vertical Spacing": LINE_HEIGHT,
                "Background Image Location": background_path(t).display().to_string(),
                "Background Image Mode": 2,
                "Blend": 0.35,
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

    let png = crate::background::terminal_png(t, BG_SIZE.0, BG_SIZE.1);
    let bg = background_path(t);
    if let Some(d) = bg.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(&bg, &png)?;
    written.push(bg);
    if term == Terminal::Warp {
        // Warp resolves the picture relative to its themes folder.
        let w = home_dir().join(format!(".warp/themes/lyraline-{}.png", t.name));
        std::fs::write(&w, &png)?;
        written.push(w);
    }
    if term == Terminal::Ghostty {
        let sp = shader_path();
        if let Some(d) = sp.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(&sp, shader(t))?;
        written.push(sp);
    }
    Ok(written)
}

const ALL: [Terminal; 5] = [Terminal::Ghostty, Terminal::Wezterm, Terminal::Kitty, Terminal::Iterm2, Terminal::Warp];

/// Whether LyraLine wrote a config for `term` before (for any theme).
fn was_set_up(term: Terminal, t: &Theme) -> bool {
    match term {
        Terminal::Warp => std::fs::read_dir(home_dir().join(".warp/themes"))
            .map(|rd| {
                rd.flatten().any(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    n.starts_with("lyraline-") && n.ends_with(".yaml")
                })
            })
            .unwrap_or(false),
        _ => target(term, t).exists(),
    }
}

/// Point Warp at the new theme, but only if a LyraLine theme is the one in use.
#[cfg(target_os = "macos")]
fn switch_warp(t: &Theme) -> bool {
    use std::process::Command;
    const DOMAIN: &str = "dev.warp.Warp-Stable";
    let read = |key: &str| -> Option<serde_json::Value> {
        let o = Command::new("defaults").args(["read", DOMAIN, key]).output().ok()?;
        serde_json::from_slice(&o.stdout).ok()
    };
    let ours = |v: &serde_json::Value| v["Custom"]["path"].as_str().is_some_and(|p| p.contains("/lyraline-"));
    let custom = serde_json::json!({"Custom": {
        "name": format!("LyraLine {}", t.name),
        "path": target(Terminal::Warp, t).display().to_string(),
    }});
    let write = |key: &str, v: &serde_json::Value| {
        Command::new("defaults").args(["write", DOMAIN, key, "-string", &v.to_string()]).status().is_ok_and(|s| s.success())
    };
    let mut changed = false;
    // Newer Warp (late 2026) keeps settings in ~/.warp/settings.toml and no longer
    // reads the theme from the defaults store below.
    let toml = home_dir().join(".warp/settings.toml");
    if let Some(updated) = std::fs::read_to_string(&toml).ok().and_then(|src| retheme_warp_toml(&src, &t.name)) {
        changed |= std::fs::write(&toml, updated).is_ok();
    }
    if read("Theme").is_some_and(|v| ours(&v)) {
        changed |= write("Theme", &custom);
    }
    if let Some(mut sel) = read("SelectedSystemThemes") {
        if ours(&sel["dark"]) {
            sel["dark"] = custom.clone();
            changed |= write("SelectedSystemThemes", &sel);
        }
    }
    changed
}

/// In Warp's settings.toml, point every theme entry that uses a LyraLine theme
/// at `name` instead. None when no entry uses one (the user picked their own).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn retheme_warp_toml(src: &str, name: &str) -> Option<String> {
    let mut in_themes = false;
    let mut changed = false;
    let mut out: Vec<String> = Vec::new();
    for line in src.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            in_themes = trimmed.starts_with("[appearance.themes]");
        }
        let old = in_themes
            .then(|| line.split_once("/lyraline-"))
            .flatten()
            .and_then(|(_, rest)| rest.split_once(".yaml"))
            .map(|(slug, _)| slug.to_string());
        match old {
            Some(old) if old != name => {
                out.push(
                    line.replace(&format!("/lyraline-{old}.yaml"), &format!("/lyraline-{name}.yaml"))
                        .replace(&format!("\"LyraLine {old}\""), &format!("\"LyraLine {name}\"")),
                );
                changed = true;
            }
            _ => out.push(line.to_string()),
        }
    }
    changed.then(|| out.join("\n") + if src.ends_with('\n') { "\n" } else { "" })
}

#[cfg(not(target_os = "macos"))]
fn switch_warp(_: &Theme) -> bool {
    false
}

/// Re-theme every terminal config LyraLine wrote before. Returns a line per
/// terminal that changed.
pub fn sync(t: &Theme) -> Vec<String> {
    let mut done = Vec::new();
    for term in ALL {
        if !was_set_up(term, t) || write(term, t).is_err() {
            continue;
        }
        let how = match term {
            Terminal::Ghostty => "Ghostty: reload its config (cmd+shift+,)",
            Terminal::Kitty => "Kitty: reload its config (ctrl+shift+F5)",
            Terminal::Wezterm => "WezTerm: picks it up automatically",
            Terminal::Iterm2 => "iTerm2: the LyraLine profile updates automatically",
            Terminal::Warp => {
                if switch_warp(t) {
                    "Warp: restart Warp to see the new colours and wallpaper"
                } else {
                    "Warp: pick it in Settings → Appearance → Themes"
                }
            }
        };
        done.push(how.to_string());
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warp_toml_follows_lyraline_theme_only() {
        let src = "[appearance.themes]\ntheme = { custom = { name = \"LyraLine miami-vice\", path = \"/h/.warp/themes/lyraline-miami-vice.yaml\" } }\n\n[terminal]\nx = 1\n";
        let out = retheme_warp_toml(src, "sakura").unwrap();
        assert!(out.contains("name = \"LyraLine sakura\"") && out.contains("/lyraline-sakura.yaml"));
        assert!(!out.contains("miami-vice") && out.ends_with("x = 1\n"));
        // Same theme, the user's own theme, or a path outside the themes section: untouched.
        assert_eq!(retheme_warp_toml(src, "miami-vice"), None);
        assert_eq!(retheme_warp_toml("[appearance.themes]\ntheme = \"dracula\"\n", "sakura"), None);
        assert_eq!(retheme_warp_toml("[other]\np = \"/lyraline-a.yaml\"\n", "sakura"), None);
    }

    #[test]
    fn every_terminal_renders() {
        let t = Theme::builtin("sakura-cyber").unwrap();
        assert!(!shader(&t).contains('@'), "every shader placeholder filled");
        for term in [Terminal::Ghostty, Terminal::Wezterm, Terminal::Kitty, Terminal::Iterm2, Terminal::Warp] {
            let s = snippet(term, &t);
            assert!(s.contains("#13111C") || s.contains("0.07"), "{term:?}");
        }
        let json: serde_json::Value = serde_json::from_str(&snippet(Terminal::Iterm2, &t)).unwrap();
        assert!(json["Profiles"][0]["Ansi 15 Color"].is_object());
    }
}
