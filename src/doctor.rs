//! `lyraline doctor`: check the install, explain anything that looks off and
//! how to fix it. It changes nothing, apart from a throwaway file it writes
//! and deletes to test that progress can be saved.

use crate::color::{BOLD, RESET};
use crate::config::{home_dir, Config, IconSet, Theme};
use crate::rpg::State;
use crate::terminal_caps::{self, Graphics};
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Ok,
    Warn,
    Fail,
}

struct Check {
    level: Level,
    label: &'static str,
    msg: String,
    fix: Option<String>,
}

fn ok(label: &'static str, msg: impl Into<String>) -> Check {
    Check { level: Level::Ok, label, msg: msg.into(), fix: None }
}
fn warn(label: &'static str, msg: impl Into<String>, fix: impl Into<String>) -> Check {
    Check { level: Level::Warn, label, msg: msg.into(), fix: Some(fix.into()) }
}
fn fail(label: &'static str, msg: impl Into<String>, fix: impl Into<String>) -> Check {
    Check { level: Level::Fail, label, msg: msg.into(), fix: Some(fix.into()) }
}

pub(crate) fn tilde(p: &Path) -> String {
    let home = home_dir();
    match p.strip_prefix(&home) {
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}

/// Lines of a shell rc file that actually run: no comments, no trailing comments.
fn live_lines(src: &str) -> Vec<&str> {
    src.lines()
        .map(|l| l.split(" #").next().unwrap_or(""))
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

fn has_hook(src: &str) -> bool {
    live_lines(src).iter().any(|l| l.contains("lyraline") && l.contains(" init "))
}

/// Other prompt themes that would overwrite PROMPT / PS1.
pub(crate) fn conflicts(src: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    for l in live_lines(src) {
        let hit = if l.contains("powerlevel10k") || l.contains("p10k.zsh") {
            Some("powerlevel10k")
        } else if l.contains("starship init") {
            Some("starship")
        } else if l.contains("oh-my-posh") {
            Some("oh-my-posh")
        } else if l.starts_with("ZSH_THEME=") && !matches!(l, "ZSH_THEME=\"\"" | "ZSH_THEME=''" | "ZSH_THEME=") {
            Some("an oh-my-zsh theme (ZSH_THEME)")
        } else {
            None
        };
        if let Some(h) = hit {
            if !found.contains(&h) {
                found.push(h);
            }
        }
    }
    found
}

/// The user's shell by name: $SHELL, or PowerShell on Windows (no $SHELL;
/// PowerShell is what sets PSModulePath).
pub(crate) fn login_shell() -> Option<String> {
    std::env::var("SHELL")
        .ok()
        .and_then(|s| Path::new(&s).file_name().map(|f| f.to_string_lossy().to_string()))
        .or_else(|| std::env::var_os("PSModulePath").map(|_| "pwsh".to_string()))
}

pub(crate) fn rc_for(shell: &str) -> Option<(PathBuf, String)> {
    let home = home_dir();
    let cfg_home = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
    let zdot = std::env::var_os("ZDOTDIR").map(PathBuf::from).unwrap_or_else(|| home.clone());
    match shell {
        "zsh" => Some((zdot.join(".zshrc"), "eval \"$(lyraline init zsh)\"".into())),
        "bash" => Some((home.join(".bashrc"), "eval \"$(lyraline init bash)\"".into())),
        "fish" => Some((cfg_home.join("fish/config.fish"), "lyraline init fish | source".into())),
        "pwsh" | "powershell" => {
            // PowerShell 7, then Windows PowerShell, then pwsh on macOS / Linux.
            let docs = home.join("Documents");
            let candidates = [
                docs.join("PowerShell/Microsoft.PowerShell_profile.ps1"),
                docs.join("WindowsPowerShell/Microsoft.PowerShell_profile.ps1"),
                cfg_home.join("powershell/Microsoft.PowerShell_profile.ps1"),
            ];
            let rc = candidates.iter().find(|p| p.is_file()).unwrap_or(&candidates[0]).clone();
            Some((rc, "Invoke-Expression (& lyraline init powershell | Out-String)".into()))
        }
        _ => None,
    }
}

fn nerd_font_installed() -> bool {
    let home = home_dir();
    let dirs = [
        home.join("Library/Fonts"),
        PathBuf::from("/Library/Fonts"),
        home.join(".local/share/fonts"),
        home.join(".fonts"),
        PathBuf::from("/usr/share/fonts"),
        PathBuf::from("/usr/local/share/fonts"),
    ];
    let is_nerd = |name: &str| {
        let n = name.to_ascii_lowercase();
        n.contains("nerd") || name.contains("NF-") || name.contains("NF.") || name.contains("NF ") || name.contains("NFM")
    };
    // Fonts sit at the top of these folders or one level down (Linux).
    dirs.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        is_nerd(&name)
            || (e.path().is_dir()
                && std::fs::read_dir(e.path())
                    .map(|rd| rd.flatten().any(|f| is_nerd(&f.file_name().to_string_lossy())))
                    .unwrap_or(false))
    })
}

/// Median wall time of `lyraline prompt`, process start included.
fn prompt_ms(exe: &Path) -> Option<u128> {
    let mut times = Vec::new();
    for _ in 0..5 {
        let t = Instant::now();
        let st = std::process::Command::new(exe)
            .args(["prompt", "--shell", "plain"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .ok()?;
        if !st.success() {
            return None;
        }
        times.push(t.elapsed().as_millis());
    }
    times.sort_unstable();
    Some(times[times.len() / 2])
}

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

fn checks() -> Vec<Check> {
    let mut out = Vec::new();

    // Binary
    let exe = std::env::current_exe().ok();
    let version = env!("CARGO_PKG_VERSION");
    match (&exe, on_path("lyraline")) {
        (Some(me), Some(first)) if first.canonicalize().ok() != me.canonicalize().ok() => out.push(warn(
            "binary",
            format!("running {} but `lyraline` on your PATH is {}", tilde(me), tilde(&first)),
            "remove the old copy, or put the directory you install to first on PATH",
        )),
        (Some(me), Some(_)) => out.push(ok("binary", format!("lyraline {version} at {}", tilde(me)))),
        (Some(me), None) => out.push(warn(
            "binary",
            format!("lyraline {version} at {}, but it isn't on your PATH", tilde(me)),
            format!("export PATH=\"{}:$PATH\"", me.parent().map(tilde).unwrap_or_default()),
        )),
        (None, _) => out.push(ok("binary", format!("lyraline {version}"))),
    }

    // Config and theme
    let cfg_path = Config::path();
    let cfg = match std::fs::read_to_string(&cfg_path) {
        Err(_) => {
            out.push(ok("config", format!("defaults ({} not created yet)", tilde(&cfg_path))));
            Config::default()
        }
        Ok(src) => match toml::from_str::<Config>(&src) {
            Ok(c) => {
                out.push(ok("config", tilde(&cfg_path)));
                c
            }
            Err(e) => {
                let first = e.to_string().lines().next().unwrap_or("").to_string();
                out.push(fail("config", format!("{} doesn't parse: {first}", tilde(&cfg_path)), "fix it with /config, or delete it to go back to defaults"));
                Config::default()
            }
        },
    };
    let theme = std::env::var("LYRALINE_THEME").unwrap_or_else(|_| cfg.theme.clone());
    if Theme::list().iter().any(|(n, _, _)| *n == theme) {
        out.push(ok("theme", theme));
    } else {
        out.push(fail("theme", format!("no theme named '{theme}', using the default"), "lyraline theme list, then lyraline theme set <name>"));
    }

    // Sprite pack
    let pack = cfg.mascot.sprite.trim();
    if !pack.is_empty() {
        let dir = crate::sprites::packs_dir().join(pack);
        if dir.join("idle.png").is_file() {
            out.push(ok("sprite", format!("pack '{pack}'")));
        } else {
            out.push(warn("sprite", format!("pack '{pack}' has no idle.png in {}, so Lyra stands in", tilde(&dir)), "lyraline sprite list, then lyraline sprite use <name>"));
        }
    }

    // Shell hook and conflicting prompt themes
    let shell = login_shell();
    match shell.as_deref().and_then(|s| rc_for(s).map(|r| (s, r))) {
        None => out.push(warn(
            "shell",
            format!("login shell '{}' isn't supported", shell.as_deref().unwrap_or("?")),
            "LyraLine hooks into zsh, bash and fish",
        )),
        Some((sh, (rc, line))) => {
            let src = std::fs::read_to_string(&rc).unwrap_or_default();
            if has_hook(&src) {
                out.push(ok("shell", format!("{sh} hook in {}", tilde(&rc))));
            } else {
                let fix = if matches!(sh, "pwsh" | "powershell") {
                    format!("Add-Content $PROFILE '{line}'")
                } else {
                    format!("echo '{line}' >> {}", tilde(&rc))
                };
                out.push(fail("shell", format!("no LyraLine hook in {}", tilde(&rc)), fix));
            }
            for c in conflicts(&src) {
                out.push(warn("conflict", format!("{c} is also set up in {}", tilde(&rc)), "turn it off, or it will overwrite LyraLine's prompt"));
            }
        }
    }

    // Terminal
    let tp = std::env::var("TERM_PROGRAM").unwrap_or_default();
    let term_name = if tp.is_empty() { std::env::var("TERM").unwrap_or_else(|_| "unknown".into()) } else { tp.clone() };
    let gfx = match terminal_caps::graphics() {
        Graphics::Kitty => "Kitty graphics",
        Graphics::Iterm => "iTerm2 inline images",
        Graphics::HalfBlock => "half-block art",
    };
    let truecolor = matches!(std::env::var("COLORTERM").as_deref(), Ok("truecolor") | Ok("24bit"));
    if truecolor || matches!(tp.as_str(), "iTerm.app" | "WezTerm" | "ghostty" | "WarpTerminal" | "vscode") {
        out.push(ok("terminal", format!("{term_name}, true colour, {gfx}")));
    } else {
        out.push(warn("terminal", format!("{term_name}, {gfx}; true colour not advertised"), "colours may look off: use a true-colour terminal, or set COLORTERM=truecolor if yours is one"));
    }
    if tp == "WarpTerminal" {
        out.push(ok("warp", "seeing Warp's prompt instead? Settings → Appearance → Prompt → Shell prompt (PS1)"));
    }
    if std::env::var_os("TMUX").is_some() {
        out.push(ok("tmux", "inside tmux: pictures fall back to half-blocks"));
    }
    if !crate::color::enabled() {
        out.push(ok("colour", "NO_COLOR is set, so LyraLine prints no colours"));
    }

    // Font
    if cfg.icons == IconSet::Plain {
        out.push(ok("font", "plain icons (no Nerd Font needed)"));
    } else if nerd_font_installed() {
        out.push(ok("font", "Nerd Font installed (make sure your terminal uses it)"));
    } else {
        out.push(warn(
            "font",
            "no Nerd Font found, so icons will show as boxes",
            "install one (macOS: brew install --cask font-terminess-ttf-nerd-font), or set icons = \"plain\"",
        ));
    }

    // Speed
    if let Some(me) = &exe {
        match prompt_ms(me) {
            Some(ms) if ms <= 40 => out.push(ok("speed", format!("prompt renders in {ms} ms here"))),
            Some(ms) => out.push(warn("speed", format!("prompt takes {ms} ms here"), "a big repo? git status is capped by [prompt] timeout_ms; lower it to trade accuracy for speed")),
            None => out.push(fail("speed", "the prompt failed to render", "run lyraline prompt to see the error")),
        }
    }

    // Saved progress
    let state = State::path();
    let dir = state.parent().map(Path::to_path_buf).unwrap_or_default();
    let probe = dir.join(".doctor-probe");
    let writable = std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    if !writable {
        out.push(fail("progress", format!("can't write to {}", tilde(&dir)), "check that folder's owner and permissions"));
    } else if state.exists() {
        let s = State::load();
        out.push(ok("progress", format!("LV {} · {} xp saved in {}", s.level(), s.xp, tilde(&state))));
    } else {
        out.push(ok("progress", format!("no XP yet; it will be saved in {}", tilde(&state))));
    }

    // /lyra
    if !cfg.ai.enabled {
        out.push(ok("/lyra", "off (opt-in: [ai] enabled = true)"));
    } else if crate::ai::has_credentials() {
        out.push(ok("/lyra", format!("on, model {}", cfg.ai.model)));
    } else {
        out.push(fail("/lyra", "on, but no Claude API credentials", "set ANTHROPIC_API_KEY, or run ant auth login"));
    }

    out
}

/// Print the report; the exit code is 1 when something is broken.
pub fn run(cfg: &Config) -> i32 {
    let p = &cfg.theme().colors;
    let results = checks();
    println!("\n  {}{BOLD}LyraLine doctor{RESET}\n", p.primary.fg());
    for c in &results {
        let (mark, col) = match c.level {
            Level::Ok => ("✓", p.success),
            Level::Warn => ("!", p.accent),
            Level::Fail => ("✗", p.danger),
        };
        println!("  {}{mark}{RESET} {}{:<10}{RESET} {}", col.fg(), p.muted.fg(), c.label, c.msg);
        if let Some(f) = &c.fix {
            println!("    {}{:<10} → {f}{RESET}", p.muted.fg(), "");
        }
    }
    let fails = results.iter().filter(|c| c.level == Level::Fail).count();
    let warns = results.iter().filter(|c| c.level == Level::Warn).count();
    println!();
    match (fails, warns) {
        (0, 0) => println!("  {}All good.{RESET} Lyra approves.\n", p.success.fg()),
        (0, w) => println!("  {}{w} thing{} worth a look{RESET}, nothing broken.\n", p.accent.fg(), if w == 1 { "" } else { "s" }),
        (f, _) => println!("  {}{f} problem{} to fix{RESET} (see → above).\n", p.danger.fg(), if f == 1 { "" } else { "s" }),
    }
    i32::from(fails > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_live_hook_only() {
        assert!(has_hook("eval \"$('/x/lyraline' init zsh)\"\n"));
        assert!(!has_hook("# eval \"$(lyraline init zsh)\"\n"));
        assert!(!has_hook("alias l=lyraline\n"));
    }

    #[test]
    fn spots_conflicting_prompts() {
        let rc = "ZSH_THEME=\"robbyrussell\"\neval \"$(starship init zsh)\"\n# source ~/.p10k.zsh\n";
        assert_eq!(conflicts(rc), vec!["an oh-my-zsh theme (ZSH_THEME)", "starship"]);
        assert!(conflicts("ZSH_THEME=\"\"\n").is_empty());
    }
}
