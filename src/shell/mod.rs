pub mod bash;
pub mod fish;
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
    ("config", "config", "open the config in $EDITOR"),
    ("help", "commands", "list these commands"),
];

pub fn slash_zsh(exe: &str) -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        s += &format!("alias /{name}=\"{exe} {args}\"\n");
    }
    s += &format!("_lyra_reload() {{ eval \"$({exe} init zsh)\"; print -P '%F{{green}}✓%f LyraLine reloaded'; }}\nalias /reload=_lyra_reload\n");
    s
}

pub fn slash_bash(exe: &str) -> String {
    let mut s = String::from("# Slash commands (/help lists them).\n");
    for (name, args, _) in SLASH {
        s += &format!("function /{name} {{ {exe} {args} \"$@\"; }}\n");
    }
    s += &format!("function /reload {{ eval \"$({exe} init bash)\"; echo '✓ LyraLine reloaded'; }}\n");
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
            .and_then(|p| p.to_str().map(String::from))
            .unwrap_or_else(|| "lyraline".into());
        let exe = format!("'{}'", exe.replace('\'', "'\\''"));
        match self {
            Shell::Zsh => zsh::init(&exe),
            Shell::Bash => bash::init(&exe),
            Shell::Fish => fish::init(&exe),
            Shell::Plain => String::new(),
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
    fn slash_commands_in_every_shell() {
        for sh in [Shell::Zsh, Shell::Bash, Shell::Fish] {
            let init = sh.init_script();
            for (name, _, _) in SLASH {
                assert!(init.contains(&format!("/{name}")), "{sh:?} /{name}");
            }
            assert!(init.contains("/reload"), "{sh:?}");
        }
    }
}
