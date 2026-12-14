//! Dev-stack and AI-agent badges. Pure file/env checks: no subprocesses,
//! so this stays well under a millisecond.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tech {
    Swift,
    Node,
    Python,
    Rust,
    Go,
    Docker,
    Salesforce,
    Claude,
    Gemini,
    Ollama,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub tech: Tech,
    pub detail: Option<String>,
}

impl Tech {
    pub fn nerd(self) -> &'static str {
        match self {
            Tech::Swift => "\u{e755}",
            Tech::Node => "\u{e718}",
            Tech::Python => "\u{e73c}",
            Tech::Rust => "\u{e7a8}",
            Tech::Go => "\u{e626}",
            Tech::Docker => "\u{f308}",
            Tech::Salesforce => "\u{f0c2}",
            Tech::Claude => "\u{f06a9}",
            Tech::Gemini => "✦",
            Tech::Ollama => "\u{f0e7}",
        }
    }

    pub fn plain(self) -> &'static str {
        match self {
            Tech::Swift => "swift",
            Tech::Node => "node",
            Tech::Python => "py",
            Tech::Rust => "rs",
            Tech::Go => "go",
            Tech::Docker => "docker",
            Tech::Salesforce => "sf",
            Tech::Claude => "claude",
            Tech::Gemini => "gemini",
            Tech::Ollama => "ollama",
        }
    }
}

fn read_trim(p: &Path) -> Option<String> {
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// target-org alias from the project's .sf/config.json, else the global one.
fn sf_org(dir: &Path) -> Option<String> {
    let candidates = [dir.join(".sf/config.json"), crate::config::home_dir().join(".sf/config.json")];
    for c in candidates {
        if let Some(s) = read_trim(&c) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                if let Some(o) = v.get("target-org").and_then(|x| x.as_str()) {
                    return Some(o.to_string());
                }
            }
        }
    }
    None
}

pub fn detect(dir: &Path) -> Vec<Badge> {
    let has = |f: &str| dir.join(f).exists();
    let mut names: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten().take(400) {
            names.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    let any_ext = |ext: &str| names.iter().any(|n| n.ends_with(ext));
    let mut out = Vec::new();
    let mut push = |tech, detail: Option<String>| out.push(Badge { tech, detail });

    if has("Package.swift") || any_ext(".xcodeproj") || any_ext(".xcworkspace") {
        push(Tech::Swift, None);
    }
    if has("package.json") {
        let v = read_trim(&dir.join(".nvmrc")).or_else(|| read_trim(&dir.join(".node-version")));
        push(Tech::Node, v);
    }
    if let Some(venv) = std::env::var_os("VIRTUAL_ENV") {
        let name = Path::new(&venv).file_name().map(|n| n.to_string_lossy().into_owned());
        push(Tech::Python, name);
    } else if has("pyproject.toml") || has("requirements.txt") || has("setup.py") {
        push(Tech::Python, None);
    }
    if has("Cargo.toml") {
        push(Tech::Rust, None);
    }
    if has("go.mod") {
        push(Tech::Go, None);
    }
    if has("Dockerfile") || has("compose.yaml") || has("compose.yml") || has("docker-compose.yml") {
        push(Tech::Docker, None);
    }
    if has("sfdx-project.json") {
        push(Tech::Salesforce, sf_org(dir));
    }
    if std::env::var_os("CLAUDECODE").is_some() {
        push(Tech::Claude, None);
    }
    if std::env::var_os("GEMINI_CLI").is_some() {
        push(Tech::Gemini, None);
    }
    if std::env::var_os("OLLAMA_HOST").is_some() {
        push(Tech::Ollama, None);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_rust_and_salesforce() {
        let dir = std::env::temp_dir().join(format!("lyra-stack-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".sf")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.join("sfdx-project.json"), "{}").unwrap();
        std::fs::write(dir.join(".sf/config.json"), r#"{"target-org":"dev-sandbox"}"#).unwrap();
        let b = detect(&dir);
        assert!(b.iter().any(|x| x.tech == Tech::Rust));
        assert!(b.contains(&Badge { tech: Tech::Salesforce, detail: Some("dev-sandbox".into()) }));
        let _ = std::fs::remove_dir_all(dir);
    }
}
