use crate::color::Rgb;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const DEFAULT_THEME: &str = "miami-vice";

/// Names of the built-in themes, in menu order.
#[cfg(test)]
pub fn builtin_names() -> impl Iterator<Item = &'static str> {
    BUILTIN.iter().map(|(n, _)| *n)
}

const BUILTIN: &[(&str, &str)] = &[
    ("miami-vice", include_str!("../themes/miami-vice.toml")),
    ("sakura-cyber", include_str!("../themes/sakura-cyber.toml")),
    ("tokyo-neon", include_str!("../themes/tokyo-neon.toml")),
    ("mecha-hud", include_str!("../themes/mecha-hud.toml")),
    ("gameboy-pocket", include_str!("../themes/gameboy-pocket.toml")),
    ("shinobi-dusk", include_str!("../themes/shinobi-dusk.toml")),
    ("spirit-forest", include_str!("../themes/spirit-forest.toml")),
    ("magical-starlight", include_str!("../themes/magical-starlight.toml")),
];

#[derive(Deserialize, Clone, Debug)]
pub struct Palette {
    pub void: Rgb,
    pub surface: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub primary: Rgb,
    pub secondary: Rgb,
    pub accent: Rgb,
    pub success: Rgb,
    pub danger: Rgb,
    pub skin: Rgb,
    pub outline: Rgb,
    pub hair: Option<Rgb>,
    pub eyes: Option<Rgb>,
    pub mouth: Option<Rgb>,
    pub blush: Option<Rgb>,
    pub clothes: Option<Rgb>,
    /// Second hair colour for the gradient (falls back to a darker `hair`).
    pub hair2: Option<Rgb>,
    /// Sunset orange used between accent and primary in gradients.
    pub warm: Option<Rgb>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Theme {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub colors: Palette,
    /// Wallpaper scene (see background::SCENES); synthwave when unset.
    #[serde(default)]
    pub scene: Option<String>,
}

impl Theme {
    pub fn parse(src: &str) -> Result<Theme, String> {
        toml::from_str(src).map_err(|e| e.to_string())
    }

    pub fn builtin(name: &str) -> Option<Theme> {
        BUILTIN
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, src)| Theme::parse(src).ok())
    }

    /// User themes in ~/.config/lyraline/themes/<name>.toml win over built-ins.
    pub fn load(name: &str) -> Theme {
        let user = config_dir().join("themes").join(format!("{name}.toml"));
        if let Ok(src) = std::fs::read_to_string(&user) {
            match Theme::parse(&src) {
                Ok(t) => return t,
                Err(e) => eprintln!("lyraline: theme {}: {e}", user.display()),
            }
        }
        Theme::builtin(name).unwrap_or_else(|| Theme::builtin(DEFAULT_THEME).expect("default theme"))
    }

    pub fn list() -> Vec<(String, String, bool)> {
        let mut out: Vec<(String, String, bool)> = BUILTIN
            .iter()
            .filter_map(|(_, src)| Theme::parse(src).ok())
            .map(|t| (t.name, t.description, true))
            .collect();
        if let Ok(rd) = std::fs::read_dir(config_dir().join("themes")) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) != Some("toml") {
                    continue;
                }
                if let Some(t) = std::fs::read_to_string(&p).ok().and_then(|s| Theme::parse(&s).ok()) {
                    out.retain(|(n, _, _)| *n != t.name);
                    out.push((t.name, t.description, false));
                }
            }
        }
        out
    }
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum IconSet {
    #[default]
    Nerd,
    Plain,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct MascotCfg {
    pub name: String,
    /// Sidekick shown with Lyra: byte, pixel, kit, or none.
    pub companion: String,
    /// Seasonal outfits (Santa hat in December, sakura in spring, …).
    pub seasonal: bool,
    /// "MM-DD": Lyra wears a party hat on this day.
    pub birthday: String,
    /// A sprite pack in ~/.config/lyraline/sprites/<name>/ to use instead of Lyra.
    pub sprite: String,
}

impl Default for MascotCfg {
    fn default() -> Self {
        MascotCfg { name: "Lyra".into(), companion: "byte".into(), seasonal: true, birthday: String::new(), sprite: String::new() }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct AnimCfg {
    /// Short one-line animations for level-ups, achievements and quests.
    pub enabled: bool,
    /// Now and then, a little ambient animation after a command.
    pub ambient: bool,
    /// Minimum minutes between ambient animations.
    pub every_min: u64,
}

impl Default for AnimCfg {
    fn default() -> Self {
        AnimCfg { enabled: true, ambient: true, every_min: 20 }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct TerminalCfg {
    /// When the theme changes, re-theme terminal configs LyraLine wrote before.
    pub sync: bool,
}

impl Default for TerminalCfg {
    fn default() -> Self {
        TerminalCfg { sync: true }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CardCfg {
    /// Where `lyraline card --publish` commits the card; empty = your profile repo.
    pub repo: String,
    /// Re-publish the card once a day, in the background.
    pub auto: bool,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct UpdateCfg {
    /// Check GitHub for a new release once a day, and offer to update in a new shell.
    pub check: bool,
}

impl Default for UpdateCfg {
    fn default() -> Self {
        UpdateCfg { check: true }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct AiCfg {
    /// `/lyra` sends your question (and the last command) to the Claude API. Off by default.
    pub enabled: bool,
    pub model: String,
}

impl Default for AiCfg {
    fn default() -> Self {
        AiCfg { enabled: false, model: "claude-opus-5-5".into() }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct PromptCfg {
    /// Hard budget for slow probes (git status). Over budget → cached/omitted.
    pub timeout_ms: u64,
    pub dir_depth: usize,
    pub min_duration_ms: u64,
    pub show_time: bool,
    /// Blank line before each prompt, so commands breathe.
    pub add_newline: bool,
}

impl Default for PromptCfg {
    fn default() -> Self {
        PromptCfg { timeout_ms: 15, dir_depth: 3, min_duration_ms: 2000, show_time: false, add_newline: true }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct SplashCfg {
    pub enabled: bool,
    /// 0 = pick automatically from terminal size; 1 (small) or 2 (large) forces a sprite size.
    pub scale: u32,
    /// Show the short command cheat-sheet (theme switching etc.) on the splash.
    pub hints: bool,
    /// Lyra blinks and the wordmark flickers for a moment (any key skips it).
    pub animate: bool,
}

impl Default for SplashCfg {
    fn default() -> Self {
        SplashCfg { enabled: true, scale: 0, hints: true, animate: true }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct AudioCfg {
    pub enabled: bool,
    pub min_duration_s: u64,
}

impl Default for AudioCfg {
    fn default() -> Self {
        AudioCfg { enabled: false, min_duration_s: 10 }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub icons: IconSet,
    pub mascot: MascotCfg,
    pub prompt: PromptCfg,
    pub splash: SplashCfg,
    pub audio: AudioCfg,
    pub animations: AnimCfg,
    pub terminal: TerminalCfg,
    pub ai: AiCfg,
    pub card: CardCfg,
    pub update: UpdateCfg,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: DEFAULT_THEME.into(),
            icons: IconSet::Nerd,
            mascot: MascotCfg::default(),
            prompt: PromptCfg::default(),
            splash: SplashCfg::default(),
            audio: AudioCfg::default(),
            animations: AnimCfg::default(),
            terminal: TerminalCfg::default(),
            ai: AiCfg::default(),
            card: CardCfg::default(),
            update: UpdateCfg::default(),
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        config_dir().join("config.toml")
    }

    pub fn load() -> Config {
        let mut cfg = match std::fs::read_to_string(Self::path()) {
            Ok(src) => toml::from_str(&src).unwrap_or_else(|e| {
                eprintln!("lyraline: config: {e}");
                Config::default()
            }),
            Err(_) => Config::default(),
        };
        if let Ok(t) = std::env::var("LYRALINE_THEME") {
            cfg.theme = t;
        }
        cfg
    }

    pub fn theme(&self) -> Theme {
        Theme::load(&self.theme)
    }

    /// Set one top-level key without clobbering the rest of the user's file.
    pub fn set_value(key: &str, value: toml::Value) -> std::io::Result<()> {
        let path = Self::path();
        let mut table: toml::Table = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_default();
        // "section.key" writes into [section].
        match key.split_once('.') {
            Some((section, k)) => {
                let entry = table.entry(section.to_string()).or_insert_with(|| toml::Value::Table(Default::default()));
                if !entry.is_table() {
                    *entry = toml::Value::Table(Default::default());
                }
                if let Some(t) = entry.as_table_mut() {
                    t.insert(k.into(), value);
                }
            }
            None => {
                table.insert(key.into(), value);
            }
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, toml::to_string_pretty(&table).unwrap_or_default())
    }
}

fn home() -> PathBuf {
    // Windows sets USERPROFILE, and usually no HOME.
    ["HOME", "USERPROFILE"]
        .iter()
        .find_map(|k| std::env::var_os(k).filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(fallback))
        .join("lyraline")
}

pub fn config_dir() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}

pub fn data_dir() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}

pub fn cache_dir() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache")
}

pub fn home_dir() -> PathBuf {
    home()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_themes_parse() {
        for (name, src) in BUILTIN {
            let t = Theme::parse(src).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(&t.name, name);
        }
    }

    #[test]
    fn partial_config_uses_defaults() {
        let c: Config = toml::from_str("theme = \"tokyo-neon\"\n[prompt]\ndir_depth = 2\n").unwrap();
        assert_eq!(c.theme, "tokyo-neon");
        assert_eq!(c.prompt.dir_depth, 2);
        assert_eq!(c.prompt.timeout_ms, 15);
        assert!(c.splash.enabled);
    }
}
