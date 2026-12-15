mod ai;
mod anim;
mod background;
mod blade;
mod card;
mod color;
mod commands;
mod companion;
mod config;
mod doctor;
mod game;
mod graphics;
mod logo;
mod picker;
mod prompt;
mod recap;
mod rpg;
mod setup;
mod update;
mod share;
mod segments;
mod shell;
mod splash;
mod sprites;
mod terminal_caps;
mod terminals;
mod themegen;
mod time;
#[cfg(windows)]
mod win;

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
        /// Outfit: none, santa, witch, party, sakura (default: today's)
        #[arg(long)]
        outfit: Option<String>,
    },
    /// Set Lyra's mood for an hour (also `/mood`); `auto` goes back to normal
    Mood { name: Option<String> },
    /// Pick Lyra's sidekick: byte, pixel, kit or none (also `/companion`)
    Companion { name: Option<String> },
    /// Trophies, unlocked and locked (also `/achievements`)
    Achievements,
    /// Today's quest and your progress (also `/quest`)
    Quest,
    /// Your last 7 days (also `/recap`)
    Recap {
        /// Write a shareable 1200×630 PNG card instead
        #[arg(long, value_name = "FILE")]
        png: Option<PathBuf>,
    },
    /// Ask Lyra a question via the Claude API (also `/lyra`; opt-in, see [ai] in the config).
    /// Pipe output in: `cargo build 2>&1 | lyraline ask why`
    Ask {
        /// For `fix`: write the suggested command here (the zsh / bash /lyra puts it on your next line)
        #[arg(long, hide = true)]
        suggest_to: Option<PathBuf>,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        question: Vec<String>,
    },
    /// Open the config in $EDITOR (also `/config`)
    Config {
        /// Only print the config file's path
        #[arg(long)]
        path: bool,
    },
    /// List the slash commands (also `/help`)
    Commands,
    /// Check the install (shell hook, font, terminal, speed) and say how to fix problems (also `/doctor`)
    Doctor,
    /// Update LyraLine to the latest release (Homebrew, install script or Windows)
    Update {
        /// Only check, don't install
        #[arg(long)]
        check: bool,
        /// From the shell hook: offer to update if a check found a new release
        #[arg(long, hide = true)]
        ask: bool,
        /// No output (for background checks)
        #[arg(long, hide = true)]
        quiet: bool,
    },
    /// Add the shell hook to your shell's config (after brew install), or remove it with --undo
    Setup {
        /// zsh, bash, fish or powershell (default: your login shell)
        #[arg(long)]
        shell: Option<String>,
        /// Remove the hook instead
        #[arg(long)]
        undo: bool,
    },
    /// Bring your own mascot: sprite packs of PNGs, one per mood
    Sprite {
        #[command(subcommand)]
        action: Option<SpriteCmd>,
    },
    /// A 1200×630 image of Lyra and your stats, made for posting
    Share {
        /// Where to write it (default: ./lyraline-share.png)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// An SVG card of your stats for your GitHub profile README
    Card {
        /// Where to write it (default: ./lyraline-card.svg)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Commit it to your GitHub profile repo with `gh` (or --repo)
        #[arg(long)]
        publish: bool,
        /// owner/name to publish to (default: [card] repo, else your profile repo)
        #[arg(long)]
        repo: Option<String>,
        #[arg(long, hide = true)]
        quiet: bool,
    },
    /// Play the animations: levelup, achievement, quest, star, walk, wave, eq, all
    Animate { what: Option<String> },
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
    /// Play Kiko's frost blade, a ninja runner (Esc quits)
    Blade {
        /// Write one demo frame to this PNG instead of playing
        #[arg(long, hide = true)]
        frame: Option<PathBuf>,
        /// For --frame: how far along the course, in metres
        #[arg(long, hide = true, default_value_t = 0)]
        meters: u32,
        /// For --frame: image width in pixels
        #[arg(long, hide = true, default_value_t = 1440)]
        width: u32,
        /// Time drawing and encoding a frame
        #[arg(long, hide = true)]
        bench: bool,
    },
    #[command(name = "__git-refresh", hide = true)]
    GitRefresh { dir: PathBuf },
}

#[derive(Subcommand)]
enum SpriteCmd {
    /// List your sprite packs
    List,
    /// Start a pack: copies Lyra's PNGs into it for you to redraw
    Init { name: String },
    /// Use a pack instead of Lyra (`lyra` goes back to her)
    Use { name: String },
}

#[derive(Subcommand)]
enum ThemeCmd {
    /// Interactive switcher with live preview (the default on a terminal)
    Pick,
    List,
    Show { name: String },
    Set { name: String },
    /// Make a theme from two or three colours
    New {
        name: String,
        #[arg(long)]
        primary: Option<String>,
        #[arg(long)]
        secondary: Option<String>,
        #[arg(long)]
        accent: Option<String>,
    },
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

/// `[card] auto`: once a day, re-publish the profile card in the background.
fn auto_publish_card(cfg: &Config, state: &mut State, today: &str) {
    if !cfg.card.auto || state.card_day == today {
        return;
    }
    state.card_day = today.to_string();
    state.save();
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe)
            .args(["card", "--publish", "--quiet"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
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

/// Celebrate what just happened (or, now and then, play an ambient scene).
/// Returns whether anything was drawn.
fn animate_outcome(cfg: &Config, theme: &Theme, state: &mut State, o: &Outcome, status: i32, now: i64) -> bool {
    if !cfg.animations.enabled || o.neutral || !terminal_caps::may_animate() {
        return false;
    }
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(now as u64);
    let mut events = Vec::new();
    if let Some(l) = o.level_up {
        events.push(anim::Event::LevelUp(l));
    }
    for id in &o.unlocked {
        if let Some(a) = game::achievement(id) {
            events.push(anim::Event::Achievement { name: a.name.into(), desc: a.desc.into() });
        }
    }
    if let Some(q) = &o.quest_done {
        events.push(anim::Event::Quest(q.clone()));
    }
    let due = now - state.last_anim_at >= cfg.animations.every_min as i64 * 60;
    if events.is_empty() && cfg.animations.ambient && status == 0 && due && seed % 4 == 0 {
        events.push(anim::Event::Ambient(seed >> 8));
    }
    if events.is_empty() {
        return false;
    }
    let buddy = companion::find(&cfg.mascot.companion);
    let mut played = false;
    for (i, ev) in events.iter().enumerate() {
        played |= anim::play(ev, theme, buddy, seed.wrapping_add(i as u64 * 7919)).is_ok();
    }
    if played {
        state.last_anim_at = now;
        state.save();
    }
    played
}

fn main() {
    #[cfg(windows)]
    win::enable_vt();
    let cli = Cli::parse();
    let now = time::now_secs();

    match cli.cmd {
        Cmd::Init { shell } => print!("{}", shell.init_script()),

        Cmd::Prompt { shell, status, duration_ms, jobs, ran, cmd } => {
            let mut cfg = Config::load();
            let theme = cfg.theme();
            let mut state = State::load();
            let outcome = if ran {
                let lt = time::local(now);
                let today = lt.date_key();
                let o = state.record_moment(&rpg::Moment {
                    status,
                    cmd: &cmd,
                    now,
                    today: &today,
                    hour: lt.hour,
                    wday: lt.wday,
                    duration_ms,
                });
                if !o.neutral {
                    state.save();
                }
                play_sound(&cfg, status, duration_ms, &o);
                auto_publish_card(&cfg, &mut state, &today);
                update::auto_check(&cfg, &today);
                Some(o)
            } else {
                None
            };
            if let Some(o) = &outcome {
                if animate_outcome(&cfg, &theme, &mut state, o, status, now) {
                    // The animation already opened a fresh line.
                    cfg.prompt.add_newline = false;
                }
            }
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

        Cmd::Mascot { mood, size, export, outfit } => {
            let cfg = Config::load();
            let theme = cfg.theme();
            let look = commands::outfit_arg(&cfg, outfit.as_deref(), now);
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
            if !color::enabled() {
                // Half-block art is nothing but colour: show the faces instead.
                for m in &moods {
                    println!("  {:<8} {}", m.name(), m.kaomoji());
                }
                return;
            }
            let sprites: Vec<Vec<String>> = moods
                .iter()
                .map(|m| graphics::halfblock(&sprites::render_look(*m, &theme, size.max(8), look)))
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
                match picker::run(&cfg) {
                    Ok(Some(name)) => commands::set_theme(&name),
                    Ok(None) => println!("{}Theme unchanged ({}).{RESET}", cfg.theme().colors.muted.fg(), cfg.theme().name),
                    Err(e) => {
                        eprintln!("lyraline: no interactive terminal ({e}). Try: lyraline theme set <name>");
                        std::process::exit(1);
                    }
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
            ThemeCmd::Set { name } => commands::set_theme(&name),
            ThemeCmd::New { name, primary, secondary, accent } => commands::theme_new(&name, primary, secondary, accent),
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
            let today = time::local(now).date_key();
            row("streak", format!("{} days  (best {})", s.current_streak(&today), s.best_streak));
            row("commits", s.commits.to_string());
            row("pushes", s.pushes.to_string());
            row("test runs", s.tests.to_string());
            row("builds", s.builds.to_string());
            row("failures", s.failures.to_string());
            if s.blade_runs > 0 {
                row("frost blade", format!("best {}  ({} runs, best combo {}x)", s.blade_best, s.blade_runs, s.blade_best_combo));
            }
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
                if color::enabled() {
                    print!("{}■ ", c.fg());
                } else {
                    print!("{} ", color::heat_cell(c, *xp, max, 1));
                }
            }
            println!("{RESET}{} (14 days){RESET}\n", p.muted.fg());
            let got = game::ACHIEVEMENTS.iter().filter(|a| s.achievements.contains_key(a.id)).count();
            row("achievements", format!("{got}/{}  (/achievements)", game::ACHIEVEMENTS.len()));
            row("quest", commands::quest_line(&s, now, &theme));
            println!();
            println!("  {}state: {}{RESET}\n", p.muted.fg(), State::path().display());
        }

        Cmd::Mood { name } => commands::mood(&Config::load(), name, now),
        Cmd::Companion { name } => commands::companion(&Config::load(), name),
        Cmd::Achievements => commands::achievements(&Config::load()),
        Cmd::Quest => commands::quest(&Config::load(), now),
        Cmd::Recap { png } => commands::recap(&Config::load(), png, now),
        Cmd::Ask { question, suggest_to } => commands::ask(&Config::load(), question, suggest_to),
        Cmd::Config { path } => commands::config(!path),
        Cmd::Commands => commands::list_commands(&Config::load()),
        Cmd::Doctor => std::process::exit(doctor::run(&Config::load())),
        Cmd::Update { check, ask, quiet } => std::process::exit(update::run(&Config::load(), check, ask, quiet)),
        Cmd::Setup { shell, undo } => std::process::exit(setup::run(shell, undo)),
        Cmd::Sprite { action } => commands::sprite(&Config::load(), action.map(|a| match a {
            SpriteCmd::List => commands::SpriteAction::List,
            SpriteCmd::Init { name } => commands::SpriteAction::Init(name),
            SpriteCmd::Use { name } => commands::SpriteAction::Use(name),
        })),
        Cmd::Share { out } => {
            let cfg = Config::load();
            let state = State::load();
            let today = time::local(now).date_key();
            let png = share::png(&cfg, &cfg.theme(), &state, current_mood(&state, now), now, &today);
            let path = out.unwrap_or_else(|| PathBuf::from("lyraline-share.png"));
            if let Err(e) = std::fs::write(&path, png) {
                eprintln!("lyraline: couldn't write {}: {e}", path.display());
                std::process::exit(1);
            }
            println!("wrote {}", path.display());
        }
        Cmd::Card { out, publish, repo, quiet } => {
            let cfg = Config::load();
            let today = time::local(now).date_key();
            let svg = card::svg(&cfg, &cfg.theme(), &State::load(), &today);
            if publish {
                let repo = repo.or_else(|| Some(cfg.card.repo.clone()).filter(|r| !r.is_empty()));
                match card::publish(&svg, repo.as_deref()) {
                    Ok(r) if !quiet => {
                        println!("✓ card is in github.com/{r}/blob/HEAD/{}", card::FILE);
                        println!("  Add it to that repo's README.md:\n\n    ![LyraLine card](./{})\n", card::FILE);
                    }
                    Ok(_) => {}
                    Err(e) => {
                        eprintln!("lyraline: {e}");
                        std::process::exit(1);
                    }
                }
            } else {
                let path = out.unwrap_or_else(|| PathBuf::from(card::FILE));
                if let Err(e) = std::fs::write(&path, svg) {
                    eprintln!("lyraline: couldn't write {}: {e}", path.display());
                    std::process::exit(1);
                }
                println!("wrote {}  (publish it with: lyraline card --publish)", path.display());
            }
        }
        Cmd::Animate { what } => commands::animate(&Config::load(), what),
        Cmd::Blade { frame, meters, width, bench } => {
            if bench {
                let (draw, enc, bytes) = blade::bench(width.min(800));
                println!("draw {draw:.1} ms · png {enc:.1} ms · {} KB a frame", bytes / 1024);
            } else if let Some(out) = frame {
                if let Err(e) = blade::still(&out, meters, width) {
                    eprintln!("lyraline: {}: {e}", out.display());
                    std::process::exit(1);
                }
            } else {
                std::process::exit(blade::run());
            }
        }

        Cmd::GitRefresh { dir } => {
            if let Some(st) = segments::git::run_status(&dir) {
                segments::git::write_cache(&dir, &st);
            }
        }
    }
}
