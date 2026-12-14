use std::env;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graphics {
    /// Kitty graphics protocol: Kitty, Ghostty, WezTerm
    Kitty,
    /// OSC 1337 inline images: iTerm2
    Iterm,
    /// Unicode ▀▄ half blocks in truecolor: works everywhere else
    HalfBlock,
}

fn var(k: &str) -> String {
    env::var(k).unwrap_or_default()
}

pub fn graphics() -> Graphics {
    match var("LYRALINE_GRAPHICS").as_str() {
        "kitty" => return Graphics::Kitty,
        "iterm" | "iterm2" => return Graphics::Iterm,
        "halfblock" | "unicode" => return Graphics::HalfBlock,
        _ => {}
    }
    let term = var("TERM");
    // Multiplexers swallow or mangle image escapes; play it safe.
    if env::var_os("TMUX").is_some() || term.starts_with("screen") || term.starts_with("tmux") {
        return Graphics::HalfBlock;
    }
    let tp = var("TERM_PROGRAM");
    if env::var_os("KITTY_WINDOW_ID").is_some()
        || term == "xterm-kitty"
        || term == "xterm-ghostty"
        || tp == "ghostty"
        || tp == "WezTerm"
    {
        return Graphics::Kitty;
    }
    if tp == "iTerm.app" || var("LC_TERMINAL") == "iTerm2" {
        return Graphics::Iterm;
    }
    Graphics::HalfBlock
}

pub fn name() -> String {
    let tp = var("TERM_PROGRAM");
    let name = match tp.as_str() {
        "ghostty" => "Ghostty",
        "WezTerm" => "WezTerm",
        "iTerm.app" => "iTerm2",
        "Apple_Terminal" => "Terminal.app",
        "vscode" => "VS Code",
        "WarpTerminal" => "Warp",
        "" if env::var_os("KITTY_WINDOW_ID").is_some() => "Kitty",
        "" => "terminal",
        other => other,
    };
    if env::var_os("TMUX").is_some() {
        format!("{name} + tmux")
    } else {
        name.to_string()
    }
}

pub fn width() -> usize {
    #[cfg(windows)]
    if let Some((w, _)) = crate::win::console_size() {
        return w;
    }
    #[cfg(unix)]
    unsafe {
        for fd in [1, 2, 0] {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
                return ws.ws_col as usize;
            }
        }
    }
    var("COLUMNS").parse().unwrap_or(80)
}

/// Pixel size of one character cell, when the terminal reports it.
pub fn cell_px() -> Option<(f32, f32)> {
    #[cfg(unix)]
    unsafe {
        for fd in [1, 2, 0] {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 && ws.ws_xpixel > 0 && ws.ws_ypixel > 0 {
                return Some((ws.ws_xpixel as f32 / ws.ws_col as f32, ws.ws_ypixel as f32 / ws.ws_row.max(1) as f32));
            }
        }
    }
    None
}

/// Cell height ÷ width; about 2 for most monospace fonts.
pub fn cell_aspect() -> f32 {
    cell_px().map(|(w, h)| (h / w).clamp(1.2, 3.0)).unwrap_or(2.1)
}

pub fn stdout_is_tty() -> bool {
    #[cfg(unix)]
    unsafe {
        libc::isatty(1) == 1
    }
    #[cfg(not(unix))]
    {
        use std::io::IsTerminal;
        std::io::stdout().is_terminal()
    }
}

pub fn stdin_is_tty() -> bool {
    #[cfg(unix)]
    unsafe {
        libc::isatty(0) == 1
    }
    #[cfg(not(unix))]
    {
        use std::io::IsTerminal;
        std::io::stdin().is_terminal()
    }
}

pub fn height() -> usize {
    #[cfg(windows)]
    if let Some((_, h)) = crate::win::console_size() {
        return h;
    }
    #[cfg(unix)]
    unsafe {
        for fd in [1, 2, 0] {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(fd, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_row > 0 {
                return ws.ws_row as usize;
            }
        }
    }
    var("LINES").parse().unwrap_or(24)
}

/// Whether animations may play here: a real terminal, not an AI agent's shell.
pub fn may_animate() -> bool {
    let set = |k: &str| env::var_os(k).is_some_and(|v| !v.is_empty());
    crate::color::enabled()
        && !(set("LYRALINE_NO_ANIM") || set("CLAUDECODE") || set("GEMINI_CLI") || set("CI") || var("TERM") == "dumb")
}
