mod background;
mod color;
mod config;
mod graphics;
mod logo;
#[cfg(unix)]
mod picker;
mod prompt;
mod rpg;
mod segments;
mod shell;
mod splash;
mod sprites;
mod terminal_caps;
mod terminals;
mod time;

use clap::{Parser, Subcommand};
use color::{BOLD, RESET};
use config::{Config, Theme};
use rpg::{Mood, Outcome, State};
use shell::Shell;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "lyraline", version, about = "Anime/cyber Powerline prompt, splash screen and RPG HUD")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the shell hook: eval "$(lyraline init zsh)"
    Init { shell: Shell },
    /// Render the prompt (called by the shell hook)
    Prompt {
        #[arg(long, value_enum, default_value = "plain")]
        shell: Shell,
        #[arg(long, default_value_t = 0, allow_negative_numbers = true)]
        status: i32,
        #[arg(long, default_value_t = 0)]
        duration_ms: u64,
        #[arg(long, default_value_t = 0)]
        jobs: u32,
        /// A command actually ran (vs. an empty Enter): award XP / update combo
        #[arg(long)]
        ran: bool,
        #[arg(long, default_value = "", allow_hyphen_values = true)]
        cmd: String,
    },
    /// Show the startup splash screen
    Splash {
        /// Called from the shell hook: respects splash.enabled and skips non-TTYs
        #[arg(long)]
        auto: bool,
        /// Force a mood: idle, happy, hyped, shocked, sleepy
        #[arg(long)]
        mood: Option<String>,
    },
    /// Preview the mascot sprites
    Mascot {
        #[arg(long)]
        mood: Option<String>,
        /// Sprite width in pixels (she keeps her proportions)
        #[arg(long, default_value_t = 24)]
        size: usize,
        /// Write <mood>.png for each mood plus an animated moods.gif into this folder
        #[arg(long, value_name = "DIR")]
        export: Option<PathBuf>,
    },
    /// Pick a theme interactively (also `/theme`), or list / show / set one
    Theme {
        #[command(subcommand)]
        action: Option<ThemeCmd>,
    },
    /// Generate theme-matched terminal configs (Ghostty, WezTerm, Kitty, iTerm2, Warp)
    SetupTerminal {
        #[arg(value_enum)]
        terminal: terminals::Terminal,
        /// Write the files instead of printing them
        #[arg(long)]
        write: bool,
    },
    /// Write the synthwave wallpaper for the current theme as a PNG
    Background {
        /// Output file
        #[arg(long, default_value = "lyraline-background.png")]
        out: PathBuf,
        /// Size as WIDTHxHEIGHT
        #[arg(long, default_value = "2560x1600")]
        size: String,
    },
    /// Show your developer RPG stats
    Stats,
    #[command(name = "__git-refresh", hide = true)]
    GitRefresh { dir: PathBuf },
}

#[derive(Subcommand)]
enum ThemeCmd {
    /// Interactive switcher with live preview (the default on a terminal)
    Pick,
    List,
    Show { name: String },
    Set { name: String },
}

fn parse_mood(s: &Option<String>) -> Option<Mood> {
    s.as_deref().map(|m| {
        Mood::from_name(m).unwrap_or_else(|| {
            eprintln!("lyraline: unknown mood '{m}' (idle, happy, hyped, shocked, sleepy)");
            std::process::exit(2)
        })
    })
}

fn current_mood(state: &State, now: i64) -> Mood {
    rpg::mood(state, time::local(now).hour, now)
}

fn play_sound(cfg: &Config, status: i32, duration_ms: u64, o: &Outcome) {
    if !cfg.audio.enabled || o.neutral {
        return;
    }
    let sound = if o.level_up.is_some() {
        "Hero"
    } else if duration_ms >= cfg.audio.min_duration_s * 1000 {
        if status == 0 { "Glass" } else { "Basso" }
    } else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        let _ = Command::new("afplay")
            .arg(format!("/System/Library/Sounds/{sound}.aiff"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(not(target_os = "macos"))]
    let _ = sound;
}

fn set_theme(name: &str) {
    if !Theme::list().iter().any(|(n, _, _)| n == name) {
        eprintln!("lyraline: no theme named '{name}'. Try: lyraline theme list");
        std::process::exit(2);
    }
    if let Err(e) = Config::set_value("theme", toml::Value::String(name.to_string())) {
        eprintln!("lyraline: could not write {}: {e}", Config::path().display());
        std::process::exit(1);
    }
    let t = Theme::load(name);
    println!("{}✓{RESET} Theme set to {}{BOLD}{name}{RESET}. Your next prompt uses it.", t.colors.success.fg(), t.colors.primary.fg());
    if std::env::var("LYRALINE_THEME").is_ok_and(|v| !v.is_empty() && v != name) {
        println!("  {}Note: LYRALINE_THEME is set in this shell and still wins here.{RESET}", t.colors.muted.fg());
    }
    println!(
        "  {}Terminal colours and wallpaper: lyraline setup-terminal <ghostty|wezterm|kitty|iterm2|warp> --write{RESET}",
        t.colors.muted.fg()
    );
}

fn main() {
    let cli = Cli::parse();
    let now = time::now_secs();

    match cli.cmd {
        Cmd::Init { shell } => print!("{}", shell.init_script()),

        Cmd::Prompt { shell, status, duration_ms, jobs, ran, cmd } => {
            let cfg = Config::load();
            let theme = cfg.theme();
            let mut state = State::load();
            let outcome = if ran {
                let o = state.record(status, &cmd, now, &time::local(now).date_key());
                if !o.neutral {
                    state.save();
                }
                play_sound(&cfg, status, duration_ms, &o);
                Some(o)
            } else {
                None
            };
            let cwd = std::env::current_dir()
                .or_else(|_| std::env::var("PWD").map(PathBuf::from))
                .unwrap_or_else(|_| PathBuf::from("/"));
            let col = segments::collect(&cwd, Duration::from_millis(cfg.prompt.timeout_ms));
            let mood = current_mood(&state, now);
            let lt = time::local(now);
            let ctx = prompt::Ctx { cwd: &cwd, status, duration_ms, jobs, shell };
            print!("{}", prompt::render(&ctx, &cfg, &theme, &state, outcome.as_ref(), mood, &col, (lt.hour, lt.minute)));
        }

        Cmd::Splash { auto, mood } => {
            let cfg = Config::load();
            // Auto mode stays out of the way: AI agent shells, dumb terminals, pipes.
            let env_set = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
            if auto
                && (!cfg.splash.enabled
                    || env_set("LYRALINE_NO_SPLASH")
                    || env_set("CLAUDECODE")
                    || env_set("GEMINI_CLI")
                    || std::env::var("TERM").is_ok_and(|t| t == "dumb")
                    || !terminal_caps::stdout_is_tty())
            {
                return;
            }
            let state = State::load();
            let mood = parse_mood(&mood).unwrap_or_else(|| current_mood(&state, now));
            splash::print(&cfg, &cfg.theme(), &state, mood, now);
        }

        Cmd::Mascot { mood, size, export } => {
            let cfg = Config::load();
            let theme = cfg.theme();
            if let Some(dir) = export {
                match graphics::export_mascot(&theme, &dir, size.max(56), 6) {
                    Ok(files) => {
                        for f in files {
                            println!("wrote {}", f.display());
                        }
                    }
                    Err(e) => {
                        eprintln!("lyraline: export failed: {e}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            let moods: Vec<Mood> = match parse_mood(&mood) {
                Some(m) => vec![m],
                None => Mood::ALL.to_vec(),
            };
            let sprites: Vec<Vec<String>> = moods
                .iter()
                .map(|m| graphics::halfblock(&sprites::render(*m, &theme, size.max(8))))
                .collect();
            let w = size.max(8);
            println!();
            for row in 0..sprites[0].len() {
                let line: Vec<&str> = sprites.iter().map(|s| s[row].as_str()).collect();
                println!("  {}", line.join("  "));
            }
            let labels: Vec<String> = moods.iter().map(|m| format!("{:^w$}", m.name())).collect();
            println!("  {}{}{RESET}", theme.colors.muted.fg(), labels.join("  "));
            let faces: Vec<String> = moods.iter().map(|m| format!("{:^w$}", m.kaomoji())).collect();
            println!("  {}{}{RESET}\n", theme.colors.primary.fg(), faces.join("  "));
        }

        Cmd::Theme { action } => match action.unwrap_or_else(|| {
            if terminal_caps::stdout_is_tty() && terminal_caps::stdin_is_tty() { ThemeCmd::Pick } else { ThemeCmd::List }
        }) {
            ThemeCmd::Pick => {
                let cfg = Config::load();
                #[cfg(unix)]
                match picker::run(&cfg) {
                    Ok(Some(name)) => set_theme(&name),
                    Ok(None) => println!("{}Theme unchanged ({}).{RESET}", cfg.theme().colors.muted.fg(), cfg.theme().name),
                    Err(e) => {
                        eprintln!("lyraline: no interactive terminal ({e}). Try: lyraline theme set <name>");
                        std::process::exit(1);
                    }
                }
                #[cfg(not(unix))]
                {
                    let _ = cfg;
                    eprintln!("lyraline: the picker needs a Unix terminal. Try: lyraline theme set <name>");
                }
            }
            ThemeCmd::List => {
                let cfg = Config::load();
                for (name, desc, builtin) in Theme::list() {
                    let t = Theme::load(&name);
                    let c = &t.colors;
                    let swatch: String = [c.void, c.surface, c.primary, c.secondary, c.accent, c.success, c.danger]
                        .iter()
                        .map(|x| format!("{}  ", x.bg()))
                        .collect();
                    let mark = if name == cfg.theme { format!("{}●", c.primary.fg()) } else { " ".into() };
                    let tag = if builtin { "" } else { " (custom)" };
                    println!("{mark} {swatch}{RESET} {BOLD}{name:<16}{RESET}{}{desc}{tag}{RESET}", c.muted.fg());
                }
            }
            ThemeCmd::Show { name } => {
                let mut cfg = Config::load();
                cfg.theme = name;
                let theme = cfg.theme();
                let state = State::load();
                splash::print(&cfg, &theme, &state, Mood::Happy, now);
                let cwd = std::env::current_dir().unwrap_or_default();
                let col = segments::collect(&cwd, Duration::from_millis(200));
                let fake = Outcome { xp: 2, combo: 7, ..Default::default() };
                let ctx = prompt::Ctx { cwd: &cwd, status: 0, duration_ms: 3400, jobs: 0, shell: Shell::Plain };
                println!("{}\n", prompt::render(&ctx, &cfg, &theme, &state, Some(&fake), Mood::Happy, &col, (12, 0)));
            }
            ThemeCmd::Set { name } => set_theme(&name),
        },

        Cmd::SetupTerminal { terminal, write } => {
            let theme = Config::load().theme();
            if write {
                match terminals::write(terminal, &theme) {
                    Ok(paths) => {
                        for p in &paths {
                            println!("wrote {}", p.display());
                        }
                        println!("\n{}", terminals::next_step(terminal, &paths[0]));
                    }
                    Err(e) => {
                        eprintln!("lyraline: {e}");
                        std::process::exit(1);
                    }
                }
            } else {
                print!("{}", terminals::snippet(terminal, &theme));
            }
        }

        Cmd::Background { out, size } => {
            let theme = Config::load().theme();
            let (w, h) = size
                .split_once('x')
                .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
                .filter(|(w, h)| (64..=8192).contains(w) && (64..=8192).contains(h))
                .unwrap_or_else(|| {
                    eprintln!("lyraline: --size wants WIDTHxHEIGHT, e.g. 2560x1600");
                    std::process::exit(2);
                });
            match std::fs::write(&out, background::png(&theme, w, h)) {
                Ok(()) => println!("wrote {}", out.display()),
                Err(e) => {
                    eprintln!("lyraline: {}: {e}", out.display());
                    std::process::exit(1);
                }
            }
        }

        Cmd::Stats => {
            let cfg = Config::load();
            let theme = cfg.theme();
            let p = &theme.colors;
            let s = State::load();
            let (into, need, frac) = s.progress();
            let rate = if s.commands > 0 { s.successes as f64 * 100.0 / s.commands as f64 } else { 0.0 };
            let mood = current_mood(&s, now);
            println!();
            println!("  {}{BOLD}{}{RESET}  {}", p.primary.fg(), cfg.mascot.name, mood.kaomoji());
            println!(
                "  {}{BOLD}LV {}{RESET}  {}{}{RESET}  {}{into}/{need} xp · {} total{RESET}",
                p.accent.fg(),
                s.level(),
                p.primary.fg(),
                prompt::xp_bar(frac, 24, '█', '░'),
                p.muted.fg(),
                s.xp
            );
            println!();
            let row = |k: &str, v: String| println!("  {}{k:<14}{RESET}{v}", p.muted.fg());
            row("commands", format!("{}  ({rate:.0}% clean)", s.commands));
            row("combo", format!("{}x  (best {}x)", s.combo, s.best_combo));
            row("commits", s.commits.to_string());
            row("pushes", s.pushes.to_string());
            row("test runs", s.tests.to_string());
            row("builds", s.builds.to_string());
            row("failures", s.failures.to_string());
            println!();
            let days: Vec<(String, u32)> = (0..14)
                .rev()
                .map(|d| {
                    let k = time::date_key_days_ago(now, d);
                    let xp = s.daily.get(&k).map(|x| x.xp).unwrap_or(0);
                    (k, xp)
                })
                .collect();
            let max = days.iter().map(|d| d.1).max().unwrap_or(0).max(1);
            print!("  {}xp / day     {RESET}", p.muted.fg());
            for (_, xp) in &days {
                let c = if *xp == 0 { p.surface } else { p.surface.mix(p.success, 0.35 + 0.65 * *xp as f32 / max as f32) };
                print!("{}■ ", c.fg());
            }
            println!("{RESET}{} (14 days){RESET}\n", p.muted.fg());
            println!("  {}state: {}{RESET}\n", p.muted.fg(), State::path().display());
        }

        Cmd::GitRefresh { dir } => {
            if let Some(st) = segments::git::run_status(&dir) {
                segments::git::write_cache(&dir, &st);
            }
        }
    }
}
