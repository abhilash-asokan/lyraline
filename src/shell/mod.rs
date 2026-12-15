pub mod bash;
pub mod fish;
pub mod powershell;
pub mod zsh;

/// Slash commands: (name, lyraline arguments, what it does).
pub const SLASH: &[(&str, &str, &str)] = &[
    ("theme", "theme", "switch theme with a live preview"),
    ("mood", "mood", "set Lyra's mood for an hour"),
    ("companion", "companion", "pick Lyra's sidekick"),
    ("stats", "stats", "your character sheet"),
    ("quest", "quest", "today's quest"),
    ("achievements", "achievements", "trophies, unlocked and locked"),
    ("recap", "recap", "your week in numbers"),
    ("lyra", "ask", "ask Lyra anything (Claude API, opt-in)"),
    ("mascot", "mascot", "Lyra in every mood"),
    ("splash", "splash", "show the splash screen"),
    ("animate", "animate", "play the animations"),
    ("blade", "blade", "Kiko's frost blade, a ninja runner"),
    ("config", "config", "open the config in $EDITOR"),
    ("doctor", "doctor", "check the install and fix problems"),
    ("help", "commands", "list these commands"),
];

pub fn slash_zsh(exe: &str) -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        if *name != "lyra" {
            s += &format!("alias /{name}=\"{exe} {args}\"\n");
        }
    }
    // /lyra fix puts the suggested command on the next prompt line, unrun.
    s += &format!(
        "_lyra_ask() {{\n  local f; f=$(mktemp) || return\n  {exe} ask --suggest-to \"$f\" \"$@\"\n  if [[ -s $f ]]; then\n    print -z -- \"$(<$f)\"\n    print -P '%F{{8}}  the suggested fix is on your prompt line: Enter runs it, or edit it first%f'\n  fi\n  command rm -f -- \"$f\"\n}}\nalias /lyra=_lyra_ask\n"
    );
    s += &format!("_lyra_reload() {{ eval \"$({exe} init zsh)\"; print -P '%F{{green}}✓%f LyraLine reloaded'; }}\nalias /reload=_lyra_reload\n");
    s
}

pub fn slash_bash(exe: &str) -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        if *name != "lyra" {
            s += &format!("function /{name} {{ {exe} {args} \"$@\"; }}\n");
        }
    }
    // /lyra fix leaves the suggested command one ↑ away in history, unrun.
    s += &format!(
        "function /lyra {{\n  local f; f=$(mktemp) || return\n  {exe} ask --suggest-to \"$f\" \"$@\"\n  if [[ -s $f ]]; then\n    history -s -- \"$(<\"$f\")\"\n    echo '  the suggested fix is in your history: press ↑ to get it'\n  fi\n  command rm -f -- \"$f\"\n}}\n"
    );
    s += &format!("function /reload {{ eval \"$({exe} init bash)\"; echo '✓ LyraLine reloaded'; }}\n");
    s
}

pub fn slash_powershell() -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        s += &format!("function global:/{name} {{ & $global:__LyraExe {args} @args }}\n");
    }
    s += "function global:/reload { Invoke-Expression (& $global:__LyraExe init powershell | Out-String); Write-Host '✓ LyraLine reloaded' }\n";
    s
}

pub fn slash_fish(exe: &str) -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        s += &format!("abbr -a -- /{name} \"{exe} {args}\" 2>/dev/null\n");
    }
    s += &format!("abbr -a -- /reload \"{exe} init fish | source\" 2>/dev/null\n");
    s
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Shell {
    Zsh,
    Bash,
    Fish,
    #[value(alias = "pwsh")]
    Powershell,
    /// Raw ANSI, no prompt-escape wrapping (for previews / other shells)
    Plain,
}

impl Shell {
    /// Wrap a zero-width escape so the shell doesn't count it toward line length.
    pub fn wrap(self, esc: &str) -> String {
        match self {
            Shell::Zsh => format!("%{{{esc}%}}"),
            Shell::Bash => format!("\\[{esc}\\]"),
            _ => esc.to_string(),
        }
    }

    /// Escape characters the shell's prompt expansion would otherwise interpret.
    pub fn text(self, s: &str) -> String {
        match self {
            Shell::Zsh => s.replace('%', "%%"),
            Shell::Bash => s.replace('\\', "\\\\").replace('$', "\\$").replace('`', "\\`"),
            _ => s.to_string(),
        }
    }

    pub fn init_script(self) -> String {
        let exe = std::env::current_exe()
            .ok()
            .and_then(|p| p.to_str().map(stable_exe))
            .unwrap_or_else(|| "lyraline".into());
        if self == Shell::Powershell {
            return powershell::init(&format!("'{}'", exe.replace('\'', "''")));
        }
        let exe = format!("'{}'", exe.replace('\'', "'\\''"));
        match self {
            Shell::Zsh => zsh::init(&exe),
            Shell::Bash => bash::init(&exe),
            Shell::Fish => fish::init(&exe),
            Shell::Plain | Shell::Powershell => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(Shell::Zsh.text("100%"), "100%%");
        assert_eq!(Shell::Bash.text("a$b\\c"), "a\\$b\\\\c");
        assert_eq!(Shell::Zsh.wrap("\x1b[0m"), "%{\x1b[0m%}");
        assert_eq!(Shell::Bash.wrap("\x1b[0m"), "\\[\x1b[0m\\]");
    }

    #[test]
    fn bash_hook_is_disarmed_until_the_first_prompt() {
        // Otherwise the rest of ~/.bashrc counts as the first command.
        let init = Shell::Bash.init_script();
        let armed_off = init.find("_lyra_pc=1\ntrap").expect("disarm before the trap");
        assert!(armed_off < init.find("trap '_lyra_preexec' DEBUG").unwrap());
    }

    #[test]
    fn slash_commands_in_every_shell() {
        for sh in [Shell::Zsh, Shell::Bash, Shell::Fish, Shell::Powershell] {
            let init = sh.init_script();
            for (name, _, _) in SLASH {
                assert!(init.contains(&format!("/{name}")), "{sh:?} /{name}");
            }
            assert!(init.contains("/reload"), "{sh:?}");
        }
    }
}

/// Homebrew runs us from a versioned Cellar path that `brew upgrade` deletes;
/// point the hook at the stable `<prefix>/bin/lyraline` link instead.
pub(crate) fn stable_exe(path: &str) -> String {
    if let Some(i) = path.find("/Cellar/lyraline/") {
        let link = format!("{}/bin/lyraline", &path[..i]);
        if std::path::Path::new(&link).exists() {
            return link;
        }
    }
    path.to_string()
}

#[cfg(test)]
mod exe_tests {
    use super::stable_exe;

    #[test]
    fn keeps_ordinary_paths() {
        assert_eq!(stable_exe("/Users/x/.local/bin/lyraline"), "/Users/x/.local/bin/lyraline");
    }

    #[test]
    fn maps_cellar_to_bin_link() {
        let root = std::env::temp_dir().join(format!("lyra-cellar-{}", std::process::id()));
        let bin = root.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("lyraline"), "").unwrap();
        let cellar = format!("{}/Cellar/lyraline/0.3.0/bin/lyraline", root.display());
        assert_eq!(stable_exe(&cellar), format!("{}/bin/lyraline", root.display()));
        std::fs::remove_dir_all(&root).unwrap();
        // No link next to the Cellar: keep the real path.
        assert_eq!(stable_exe("/nowhere/Cellar/lyraline/1/bin/lyraline"), "/nowhere/Cellar/lyraline/1/bin/lyraline");
    }
}
