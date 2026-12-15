//! Update checks and `lyraline update`.
//!
//! Once a day the prompt starts `lyraline update --check --quiet` in the
//! background, which asks GitHub for the latest release and saves the answer
//! in the cache folder. A new shell window then runs `lyraline update --ask`,
//! which only reads that file: if a newer version is out it asks once a day
//! whether to update. Off with `[update] check = false` or
//! LYRALINE_NO_UPDATE_CHECK.

use crate::config::{cache_dir, Config};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REPO: &str = "abhilash-asokan/lyraline";
const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Deserialize, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Seen {
    /// Day of the last background check.
    pub checked: String,
    /// Latest release version found, without the `v`.
    pub latest: String,
    /// Day we last asked.
    pub asked: String,
    /// A version the user chose to skip.
    pub skipped: String,
}

fn seen_path() -> PathBuf {
    cache_dir().join("update.json")
}

fn load() -> Seen {
    std::fs::read_to_string(seen_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save(s: &Seen) {
    let p = seen_path();
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(j) = serde_json::to_string(s) {
        let _ = std::fs::write(p, j);
    }
}

/// `0.3.10` > `0.3.9`; anything unparsable is never newer.
pub fn newer(latest: &str, current: &str) -> bool {
    let parse = |v: &str| -> Option<Vec<u64>> { v.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect() };
    match (parse(latest), parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

fn enabled(cfg: &Config) -> bool {
    cfg.update.check && std::env::var_os("LYRALINE_NO_UPDATE_CHECK").is_none_or(|v| v.is_empty()) && std::env::var_os("CI").is_none()
}

/// Called from the prompt: once a day, check in the background.
pub fn auto_check(cfg: &Config, today: &str) {
    if !enabled(cfg) {
        return;
    }
    let mut s = load();
    if s.checked == today {
        return;
    }
    // Mark first, so a slow or failed check doesn't respawn on every prompt.
    s.checked = today.to_string();
    save(&s);
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe)
            .args(["update", "--check", "--quiet"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

/// Latest release tag from GitHub, e.g. "0.3.2". One request, 10 s at most.
fn fetch_latest() -> Option<String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let o = Command::new("curl")
        .args(["-fsSL", "--max-time", "10", "-H", "Accept: application/vnd.github+json", "-A", "lyraline-update-check", &url])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !o.status.success() {
        return None;
    }
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).ok()?;
    let tag = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    tag.split('.').all(|p| p.parse::<u64>().is_ok()).then_some(tag)
}

/// Whether a new shell should ask today.
pub fn should_ask(s: &Seen, current: &str, today: &str) -> bool {
    !s.latest.is_empty() && newer(&s.latest, current) && s.skipped != s.latest && s.asked != today
}

#[derive(Debug, PartialEq)]
pub enum Method {
    Homebrew,
    Script,
    Windows,
    Source,
}

/// How this copy was installed, from where it runs.
pub fn method_for(exe: &Path, home: &Path) -> Method {
    let p = exe.to_string_lossy().replace('\\', "/");
    if p.contains("/Cellar/lyraline/") || p.starts_with("/opt/homebrew/") || p.starts_with("/home/linuxbrew/") || p.starts_with("/usr/local/Cellar/") {
        Method::Homebrew
    } else if p.contains("/target/release/") || p.contains("/target/debug/") || p.contains("/.cargo/bin/") {
        Method::Source
    } else if cfg!(windows) {
        Method::Windows
    } else if exe.parent() == Some(home.join(".local/bin").as_path()) {
        Method::Script
    } else {
        Method::Source
    }
}

fn method() -> Method {
    let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).unwrap_or_default();
    method_for(&exe, &crate::config::home_dir())
}

/// Run the upgrade for this install. Returns whether it worked.
fn upgrade() -> bool {
    let run = |cmd: &mut Command| cmd.status().is_ok_and(|s| s.success());
    match method() {
        Method::Homebrew => {
            println!("→ brew upgrade lyraline");
            run(Command::new("brew").args(["update", "--quiet"])) && run(Command::new("brew").args(["upgrade", "lyraline"]))
        }
        Method::Script => {
            println!("→ re-running the install script (your hook stays as it is)");
            let script = format!("curl -fsSL https://raw.githubusercontent.com/{REPO}/main/install.sh | bash -s -- --no-hook");
            run(Command::new("bash").args(["-c", &script]))
        }
        Method::Windows => {
            println!("→ re-running install.ps1 (your profile stays as it is)");
            let script = format!("& ([scriptblock]::Create((irm https://raw.githubusercontent.com/{REPO}/main/install.ps1))) -NoHook");
            run(Command::new("powershell").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]))
        }
        Method::Source => {
            println!("This copy was built from source. Update it with: git pull && ./install.sh");
            false
        }
    }
}

/// One line from the terminal, even when stdin is redirected.
fn read_answer() -> Option<String> {
    #[cfg(unix)]
    let tty = std::fs::File::open("/dev/tty").ok()?;
    #[cfg(windows)]
    let tty = std::fs::File::open("CONIN$").ok()?;
    let mut line = String::new();
    // End of input (Ctrl-D, closed terminal) is not a yes.
    match std::io::BufReader::new(tty).read_line(&mut line) {
        Ok(n) if n > 0 => Some(line.trim().to_lowercase()),
        _ => None,
    }
}

/// `lyraline update --ask`, from a new shell window: reads the saved check only.
fn ask(cfg: &Config) -> i32 {
    let env_set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
    if !enabled(cfg) || env_set("CLAUDECODE") || env_set("GEMINI_CLI") || !std::io::stdout().is_terminal() || !std::io::stdin().is_terminal() {
        return 0;
    }
    let today = crate::time::local(crate::time::now_secs()).date_key();
    let mut s = load();
    if !should_ask(&s, CURRENT, &today) {
        return 0;
    }
    s.asked = today;
    save(&s);
    print!("✨ LyraLine {} is out (you have {CURRENT}). Update now? [Y/n/s = skip this version] ", s.latest);
    let _ = std::io::stdout().flush();
    match read_answer().as_deref() {
        Some("" | "y" | "yes") => {
            if upgrade() {
                println!("✓ Updated to {}. Open a new tab to use it.", s.latest);
            } else if method() != Method::Source {
                println!("Update didn't finish. Try again any time with: lyraline update");
            }
        }
        Some("s" | "skip") => {
            s.skipped = s.latest.clone();
            save(&s);
            println!("OK, skipping {}. You'll hear about the next one.", s.latest);
        }
        Some(_) => println!("OK, I'll ask again tomorrow. Or run: lyraline update"),
        None => println!("\nOK, I'll ask again tomorrow. Or run: lyraline update"),
    }
    0
}

pub fn run(cfg: &Config, check: bool, ask_mode: bool, quiet: bool) -> i32 {
    if ask_mode {
        return ask(cfg);
    }
    let Some(latest) = fetch_latest() else {
        if !quiet {
            eprintln!("lyraline: couldn't reach GitHub to check for updates");
        }
        return 1;
    };
    let mut s = load();
    s.latest = latest.clone();
    s.checked = crate::time::local(crate::time::now_secs()).date_key();
    save(&s);
    let newer = newer(&latest, CURRENT);
    if check {
        if !quiet {
            if newer {
                println!("LyraLine {latest} is out (you have {CURRENT}). Update with: lyraline update");
            } else {
                println!("You're on the latest LyraLine ({CURRENT}).");
            }
        }
        return 0;
    }
    if !newer {
        println!("You're on the latest LyraLine ({CURRENT}).");
        return 0;
    }
    println!("Updating LyraLine {CURRENT} → {latest}");
    if upgrade() {
        println!("✓ Updated. Open a new tab to use it.");
        0
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(newer("0.3.10", "0.3.9"));
        assert!(newer("v1.0.0", "0.9.9"));
        assert!(!newer("0.3.2", "0.3.2"));
        assert!(!newer("0.3.1", "0.3.2"));
        assert!(!newer("garbage", "0.3.2"));
    }

    #[test]
    fn asks_once_a_day_and_respects_skip() {
        let mut s = Seen { latest: "0.4.0".into(), ..Default::default() };
        assert!(should_ask(&s, "0.3.2", "2026-12-15"));
        s.asked = "2026-12-15".into();
        assert!(!should_ask(&s, "0.3.2", "2026-12-15"));
        assert!(should_ask(&s, "0.3.2", "2026-12-16"));
        s.skipped = "0.4.0".into();
        assert!(!should_ask(&s, "0.3.2", "2026-12-16"));
        s.latest = "0.4.1".into();
        assert!(should_ask(&s, "0.3.2", "2026-12-16"));
        assert!(!should_ask(&Seen::default(), "0.3.2", "2026-12-16"));
    }

    #[test]
    fn knows_how_it_was_installed() {
        let home = Path::new("/Users/me");
        assert_eq!(method_for(Path::new("/opt/homebrew/Cellar/lyraline/0.3.2/bin/lyraline"), home), Method::Homebrew);
        assert_eq!(method_for(Path::new("/home/linuxbrew/.linuxbrew/bin/lyraline"), home), Method::Homebrew);
        assert_eq!(method_for(Path::new("/Users/me/src/lyraline/target/release/lyraline"), home), Method::Source);
        if !cfg!(windows) {
            assert_eq!(method_for(Path::new("/Users/me/.local/bin/lyraline"), home), Method::Script);
            assert_eq!(method_for(Path::new("/usr/bin/lyraline"), home), Method::Source);
        }
    }
}
