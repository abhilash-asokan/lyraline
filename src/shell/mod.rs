pub mod bash;
pub mod fish;
pub mod zsh;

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
}
