//! `/lyra`: ask Lyra a question, in character, through the Claude API.
//!
//! Off by default (`[ai] enabled = true` turns it on): LyraLine otherwise
//! makes no network calls. Rust has no official Anthropic SDK, so this sends
//! one Messages API request with `curl`. The key goes to curl on stdin, never
//! on its command line, so other users can't see it in `ps`.

use crate::config::{cache_dir, Config};
use crate::rpg::State;
use std::io::Write;
use std::process::{Command, Stdio};

const API: &str = "https://api.anthropic.com/v1/messages";
/// Piped input beyond this is cut, and the reply says so.
const MAX_PIPED: usize = 60_000;
/// Models that accept server-side refusal fallbacks.
const FALLBACK_MODELS: &[&str] = &["claude-fable-5-2", "claude-fable-5-1", "claude-opus-5-5", "claude-opus-5", "claude-sonnet-5-5"];

enum Auth {
    Key(String),
    Bearer(String),
}

/// Whether `/lyra` could authenticate (no network call).
pub fn has_credentials() -> bool {
    auth().is_ok()
}

fn auth() -> Result<Auth, String> {
    if let Ok(k) = std::env::var("ANTHROPIC_API_KEY") {
        if !k.trim().is_empty() {
            return Ok(Auth::Key(k.trim().to_string()));
        }
    }
    // A Claude Console sign-in from `ant auth login` works too.
    let out = Command::new("ant")
        .args(["auth", "print-credentials", "--access-token"])
        .stderr(Stdio::null())
        .output();
    if let Ok(o) = out {
        let tok = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if o.status.success() && !tok.is_empty() && !tok.contains(char::is_whitespace) {
            return Ok(Auth::Bearer(tok));
        }
    }
    Err("no Claude API credentials. Run `ant auth login` (or set ANTHROPIC_API_KEY), then try again.".into())
}

fn system_prompt(name: &str) -> String {
    format!(
        "You are {name}, a cheerful anime pixel-art mascot who lives in the user's terminal prompt \
         (the LyraLine shell theme). Stay in character, a little playful, but be genuinely useful: \
         answer like a sharp senior engineer would. Keep it short: a few sentences, or a small code \
         block when a command or fix helps. Plain text for a terminal: no markdown headings, no tables."
    )
}

/// Build the request body. Public for tests.
pub fn body(cfg: &Config, question: &str, state: &State, piped: Option<&str>) -> serde_json::Value {
    let mut user = String::new();
    if !state.last_cmd.is_empty() {
        user += &format!("My last command was `{}` (exit status {}).\n", state.last_cmd, state.last_status);
    }
    if let Ok(cwd) = std::env::current_dir() {
        user += &format!("Current directory: {}\n", cwd.display());
    }
    if let Some(p) = piped {
        user += &format!("\nHere is the output I piped in:\n<output>\n{p}\n</output>\n");
    }
    user += "\n";
    user += if question.trim().is_empty() {
        if state.last_status != 0 {
            "Why did my last command fail, and how do I fix it?"
        } else {
            "Any tips for what I just ran?"
        }
    } else {
        question
    };
    let mut b = serde_json::json!({
        "model": cfg.ai.model,
        "max_tokens": 16000,
        "system": system_prompt(&cfg.mascot.name),
        "output_config": {"effort": "low"},
        "messages": [{"role": "user", "content": user}],
    });
    if FALLBACK_MODELS.contains(&cfg.ai.model.as_str()) {
        b["fallbacks"] = serde_json::json!("default");
    }
    b
}

/// Ask and return the reply text.
pub fn ask(cfg: &Config, question: &str, state: &State, piped: Option<String>) -> Result<String, String> {
    if !cfg.ai.enabled {
        return Err(format!(
            "/lyra is off: it sends your question and last command to the Claude API.\n\
             Turn it on in {} with:\n\n  [ai]\n  enabled = true",
            Config::path().display()
        ));
    }
    let mut note = String::new();
    let piped = piped.map(|p| {
        if p.len() > MAX_PIPED {
            let mut cut = MAX_PIPED;
            while !p.is_char_boundary(cut) {
                cut -= 1;
            }
            note = format!("\n\n(only the first {} KB of the piped output was sent)", MAX_PIPED / 1000);
            p[..cut].to_string()
        } else {
            p
        }
    });
    let req = body(cfg, question, state, piped.as_deref());
    let auth = auth()?;

    let dir = cache_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let file = dir.join(format!("ask-{}.json", std::process::id()));
    write_private(&file, req.to_string().as_bytes()).map_err(|e| e.to_string())?;

    let mut conf = String::from("header = \"content-type: application/json\"\nheader = \"anthropic-version: 2026-10-21\"\n");
    if req.get("fallbacks").is_some() {
        conf += "header = \"anthropic-beta: server-side-fallback-2026-07-01\"\n";
    }
    conf += &match auth {
        Auth::Key(k) => format!("header = \"x-api-key: {k}\"\n"),
        Auth::Bearer(t) => format!("header = \"authorization: Bearer {t}\"\n"),
    };
    let child = Command::new("curl")
        .args(["-sS", "--max-time", "120", "-K", "-", "--data-binary"])
        .arg(format!("@{}", file.display()))
        .arg(API)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let result = (|| {
        let mut child = child.map_err(|e| format!("could not run curl: {e}"))?;
        child.stdin.take().ok_or("curl stdin")?.write_all(conf.as_bytes()).map_err(|e| e.to_string())?;
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("request failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        parse(&out.stdout)
    })();
    let _ = std::fs::remove_file(&file);
    result.map(|r| r + &note)
}

#[cfg(unix)]
fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path)?;
    f.write_all(bytes)
}

#[cfg(not(unix))]
fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}

/// Pull the reply text out of a Messages API response.
pub fn parse(raw: &[u8]) -> Result<String, String> {
    let v: serde_json::Value = serde_json::from_slice(raw).map_err(|_| "unexpected reply from the API".to_string())?;
    if v["type"] == "error" {
        return Err(format!("API error: {}", v["error"]["message"].as_str().unwrap_or("unknown")));
    }
    if v["stop_reason"] == "refusal" {
        return Ok("Hmm, I can't help with that one. Try asking it a different way?".into());
    }
    let text: Vec<&str> = v["content"]
        .as_array()
        .map(|a| a.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect())
        .unwrap_or_default();
    if text.is_empty() {
        return Err("the API returned no text".into());
    }
    let mut s = text.join("").trim().to_string();
    if v["stop_reason"] == "max_tokens" {
        s += "\n(…cut off: the answer hit the length limit)";
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_shape() {
        let mut cfg = Config::default();
        cfg.ai.enabled = true;
        let state = State { last_cmd: "cargo build".into(), last_status: 101, ..Default::default() };
        let b = body(&cfg, "", &state, Some("error[E0502]"));
        assert_eq!(b["model"], "claude-opus-5-5");
        assert_eq!(b["fallbacks"], "default");
        assert_eq!(b["output_config"]["effort"], "low");
        let msg = b["messages"][0]["content"].as_str().unwrap();
        assert!(msg.contains("cargo build") && msg.contains("101") && msg.contains("E0502"));
        assert!(msg.contains("Why did my last command fail"));
    }

    #[test]
    fn other_models_skip_fallbacks() {
        let mut cfg = Config::default();
        cfg.ai.model = "claude-haiku-5-5".into();
        assert!(body(&cfg, "hi", &State::default(), None).get("fallbacks").is_none());
    }

    #[test]
    fn parses_replies() {
        let ok = br#"{"type":"message","stop_reason":"end_turn","content":[{"type":"thinking","thinking":""},{"type":"text","text":" Try cargo clean. "}]}"#;
        assert_eq!(parse(ok).unwrap(), "Try cargo clean.");
        let err = br#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#;
        assert!(parse(err).unwrap_err().contains("invalid x-api-key"));
        let refusal = br#"{"type":"message","stop_reason":"refusal","content":[]}"#;
        assert!(parse(refusal).is_ok());
    }

    #[test]
    fn off_by_default() {
        assert!(ask(&Config::default(), "hi", &State::default(), None).unwrap_err().contains("enabled = true"));
    }
}
