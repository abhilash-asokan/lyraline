//! `lyraline setup`: add (or with --undo, remove) the shell hook, for installs
//! that can't edit your shell config themselves (Homebrew, cargo install).
//! Writes the same marked block as install.sh / install.ps1.

use crate::doctor::{conflicts, login_shell, rc_for, tilde};

pub const BEGIN: &str = "# >>> lyraline >>>";
pub const END: &str = "# <<< lyraline <<<";

/// `src` without our marked block (and the blank line we put before it).
pub fn strip_block(src: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut blanks = 0;
    let mut skip = false;
    for line in src.lines() {
        if line == BEGIN {
            skip = true;
            blanks = 0;
            continue;
        }
        if skip {
            skip = line != END;
            continue;
        }
        if line.is_empty() {
            blanks += 1;
            continue;
        }
        out.extend(std::iter::repeat("").take(blanks));
        blanks = 0;
        out.push(line);
    }
    out.extend(std::iter::repeat("").take(blanks));
    let mut s = out.join("\n");
    if !s.is_empty() {
        s.push('\n');
    }
    s
}

/// `src` with exactly one hook block at the end.
pub fn with_block(src: &str, hook: &str) -> String {
    let mut s = strip_block(src);
    if !s.is_empty() && !s.ends_with("\n\n") {
        s.push('\n');
    }
    s += &format!("{BEGIN}\n# Added by lyraline setup. Remove with: lyraline setup --undo\n{hook}\n{END}\n");
    s
}

/// The hook line, pointing at this binary by its full path.
fn hook_line(shell: &str) -> Option<String> {
    let exe = std::env::current_exe().ok().and_then(|p| p.to_str().map(crate::shell::stable_exe))?;
    Some(match shell {
        "zsh" => format!("eval \"$('{}' init zsh)\"", exe.replace('\'', "'\\''")),
        "bash" => format!("eval \"$('{}' init bash)\"", exe.replace('\'', "'\\''")),
        "fish" => format!("'{}' init fish | source", exe.replace('\'', "\\'")),
        "pwsh" | "powershell" => format!("Invoke-Expression (& '{}' init powershell | Out-String)", exe.replace('\'', "''")),
        _ => return None,
    })
}

pub fn run(shell: Option<String>, undo: bool) -> i32 {
    let Some(sh) = shell.or_else(login_shell) else {
        eprintln!("lyraline: couldn't tell your shell; pass one: lyraline setup --shell zsh|bash|fish|powershell");
        return 2;
    };
    let sh = if sh == "powershell" { "pwsh".to_string() } else { sh };
    let (Some((rc, _)), Some(hook)) = (rc_for(&sh), hook_line(&sh)) else {
        eprintln!("lyraline: '{sh}' isn't supported; LyraLine hooks into zsh, bash, fish and PowerShell");
        return 2;
    };
    let src = std::fs::read_to_string(&rc).unwrap_or_default();

    if undo {
        if !src.contains(BEGIN) {
            println!("No LyraLine hook in {}; nothing to undo.", tilde(&rc));
            return 0;
        }
        if let Err(e) = std::fs::write(&rc, strip_block(&src)) {
            eprintln!("lyraline: couldn't write {}: {e}", tilde(&rc));
            return 1;
        }
        println!("✓ removed the LyraLine hook from {}. Open a new tab to go back to your old prompt.", tilde(&rc));
        return 0;
    }

    if let Some(dir) = rc.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let updated = src.contains(BEGIN);
    if let Err(e) = std::fs::write(&rc, with_block(&src, &hook)) {
        eprintln!("lyraline: couldn't write {}: {e}", tilde(&rc));
        return 1;
    }
    println!("✓ {} the LyraLine hook in {}", if updated { "updated" } else { "added" }, tilde(&rc));
    for c in conflicts(&src) {
        println!("! {c} is also set up in {}: turn it off, or it will overwrite LyraLine's prompt", tilde(&rc));
    }
    if sh == "bash" && cfg!(target_os = "macos") {
        let profile = crate::config::home_dir().join(".bash_profile");
        let sources = std::fs::read_to_string(&profile).is_ok_and(|s| s.contains("bashrc"));
        if !sources {
            println!("! macOS bash reads ~/.bash_profile: make sure it sources ~/.bashrc");
        }
    }
    if std::env::var("TERM_PROGRAM").is_ok_and(|t| t == "WarpTerminal") {
        println!("! Warp: enable Settings → Appearance → Prompt → Shell prompt (PS1)");
    }
    let reload = match sh.as_str() {
        "pwsh" => "open a new tab".to_string(),
        s => format!("open a new tab, or run: exec {s}"),
    };
    println!("  Done! To see Lyra, {reload}. Something off? lyraline doctor");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_once_and_replaces() {
        let rc = "export A=1\n";
        let once = with_block(rc, "eval one");
        assert_eq!(once, format!("export A=1\n\n{BEGIN}\n# Added by lyraline setup. Remove with: lyraline setup --undo\neval one\n{END}\n"));
        let twice = with_block(&once, "eval two");
        assert_eq!(twice.matches(BEGIN).count(), 1);
        assert!(twice.contains("eval two") && !twice.contains("eval one"));
    }

    #[test]
    fn undo_restores_the_original() {
        let rc = "export A=1\n\nalias x=y\n";
        assert_eq!(strip_block(&with_block(rc, "eval h")), rc);
        assert_eq!(strip_block(""), "");
        assert_eq!(with_block("", "eval h").lines().next(), Some(BEGIN));
    }

    #[test]
    fn keeps_what_comes_after_the_block() {
        let rc = format!("a\n\n{BEGIN}\nold\n{END}\nb\n");
        assert_eq!(strip_block(&rc), "a\nb\n");
    }
}
