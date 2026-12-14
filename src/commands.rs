//! Handlers for the smaller subcommands (most have a `/slash` shortcut).

use crate::color::{Rgb, BOLD, RESET};
use crate::companion;
use crate::config::{config_dir, Config, Theme};
use crate::game::{self, ACHIEVEMENTS};
use crate::graphics;
use crate::recap::{self, Week};
use crate::rpg::{Mood, State};
use crate::shell::SLASH;
use crate::sprites::{self, Look, Outfit};
use crate::{anim, terminal_caps, terminals, themegen, time};

fn die(msg: impl std::fmt::Display) -> ! {
    eprintln!("lyraline: {msg}");
    std::process::exit(1)
}

fn interactive() -> bool {
    terminal_caps::stdout_is_tty() && terminal_caps::stdin_is_tty()
}

// ── Sprite packs ────────────────────────────────────────────────────────────

pub enum SpriteAction {
    List,
    Init(String),
    Use(String),
}

fn valid_pack_name(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn sprite(cfg: &Config, action: Option<SpriteAction>) {
    let dir = sprites::packs_dir();
    match action.unwrap_or(SpriteAction::List) {
        SpriteAction::List => {
            let mut packs: Vec<String> = std::fs::read_dir(&dir)
                .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect())
                .unwrap_or_default();
            packs.sort();
            let active = cfg.mascot.sprite.trim();
            let mark = |on: bool| if on { "●" } else { " " };
            println!("{} lyra  (built in)", mark(active.is_empty()));
            for p in &packs {
                println!("{} {p}", mark(p == active));
            }
            println!("\nPacks live in {}. Start one with: lyraline sprite init <name>", dir.display());
        }
        SpriteAction::Init(name) => {
            if !valid_pack_name(&name) {
                die("pack names use letters, digits, - and _");
            }
            let pack = dir.join(&name);
            if pack.exists() {
                die(format!("{} already exists", pack.display()));
            }
            if let Err(e) = std::fs::create_dir_all(&pack) {
                die(format!("couldn't create {}: {e}", pack.display()));
            }
            let theme = cfg.theme();
            for m in Mood::ALL {
                let png = graphics::to_png(&sprites::lyra(m, &theme, 56, Look::default()), 1);
                if let Err(e) = std::fs::write(pack.join(format!("{}.png", m.name())), png) {
                    die(format!("couldn't write the template: {e}"));
                }
            }
            println!("✓ {} has Lyra's five moods as 56px-wide PNGs.", pack.display());
            println!("  Redraw them in any pixel editor (any size works; transparent = background).");
            println!("  Missing moods fall back to idle.png. Then: lyraline sprite use {name}");
        }
        SpriteAction::Use(name) => {
            let value = if name == "lyra" {
                String::new()
            } else {
                if !dir.join(&name).join("idle.png").is_file() {
                    die(format!("no pack '{name}' with an idle.png in {}", dir.display()));
                }
                name.clone()
            };
            if let Err(e) = Config::set_value("mascot.sprite", toml::Value::String(value)) {
                die(format!("couldn't save the config: {e}"));
            }
            println!("✓ mascot: {name}. Try: lyraline mascot");
        }
    }
}

// ── Theme ───────────────────────────────────────────────────────────────────

pub fn set_theme(name: &str) {
    if !Theme::list().iter().any(|(n, _, _)| n == name) {
        eprintln!("lyraline: no theme named '{name}'. Try: lyraline theme list");
        std::process::exit(2);
    }
    if let Err(e) = Config::set_value("theme", toml::Value::String(name.to_string())) {
        die(format!("could not write {}: {e}", Config::path().display()));
    }
    let t = Theme::load(name);
    let p = &t.colors;
    println!("{}✓{RESET} Theme set to {}{BOLD}{name}{RESET}. Your next prompt uses it.", p.success.fg(), p.primary.fg());
    if std::env::var("LYRALINE_THEME").is_ok_and(|v| !v.is_empty() && v != name) {
        println!("  {}Note: LYRALINE_THEME is set in this shell and still wins here.{RESET}", p.muted.fg());
    }
    let synced = if Config::load().terminal.sync { terminals::sync(&t) } else { Vec::new() };
    if synced.is_empty() {
        println!(
            "  {}Terminal colours and wallpaper: lyraline setup-terminal <ghostty|wezterm|kitty|iterm2|warp> --write{RESET}",
            p.muted.fg()
        );
    }
    for s in synced {
        println!("  {}✓{RESET} {}{s}{RESET}", p.success.fg(), p.muted.fg());
    }
}

pub fn theme_new(name: &str, primary: Option<String>, secondary: Option<String>, accent: Option<String>) {
    if !themegen::valid_name(name) {
        die("theme names use letters, digits, - and _ (up to 32 characters)");
    }
    let ask = |label: &str, given: Option<String>, example: &str| -> Option<Rgb> {
        let raw = match given {
            Some(g) => g,
            None if interactive() => {
                print!("{label} colour (hex, e.g. {example}): ");
                let _ = std::io::Write::flush(&mut std::io::stdout());
                let mut s = String::new();
                let _ = std::io::stdin().read_line(&mut s);
                s
            }
            None => return None,
        };
        if raw.trim().is_empty() {
            return None;
        }
        Some(Rgb::parse(&raw).unwrap_or_else(|| die(format!("'{}' is not a hex colour like #FF3EA5", raw.trim()))))
    };
    let primary = ask("Primary", primary, "#FF3EA5").unwrap_or_else(|| die("a primary colour is needed: --primary '#FF3EA5'"));
    let secondary = ask("Secondary", secondary, "#2DE2E6").unwrap_or_else(|| primary.mix(Rgb(0, 200, 255), 0.6));
    let accent = ask("Accent (enter to skip)", accent, "#FFD319");
    let src = themegen::generate(name, primary, secondary, accent);
    let path = config_dir().join("themes").join(format!("{name}.toml"));
    if path.exists() {
        die(format!("{} already exists; pick another name or delete it", path.display()));
    }
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    if let Err(e) = std::fs::write(&path, &src) {
        die(format!("{}: {e}", path.display()));
    }
    let t = Theme::parse(&src).unwrap_or_else(|e| die(e));
    let c = &t.colors;
    let swatch: String =
        [c.void, c.surface, c.primary, c.secondary, c.accent, c.success, c.danger].iter().map(|x| format!("{}  ", x.bg())).collect();
    println!("\n  {swatch}{RESET}  {}{BOLD}{name}{RESET}\n", c.primary.fg());
    for l in graphics::halfblock(&sprites::render(Mood::Happy, &t, 20)) {
        println!("  {l}");
    }
    println!("\n{}✓{RESET} Wrote {}", c.success.fg(), path.display());
    println!("  {}Try it with /theme, or: lyraline theme set {name}. Tweak any hex code in that file.{RESET}", c.muted.fg());
}

// ── Mood & companion ────────────────────────────────────────────────────────

pub fn mood(cfg: &Config, name: Option<String>, now: i64) {
    let mut state = State::load();
    let theme = cfg.theme();
    let p = &theme.colors;
    let choice: Option<String> = match name {
        Some(n) => Some(n),
        None if interactive() => {
            let mut opts: Vec<&str> = vec!["auto"];
            opts.extend(Mood::ALL.iter().map(|m| m.name()));
            let items: Vec<crate::picker::Item> = opts
                .iter()
                .map(|o| crate::picker::Item {
                    label: o.to_string(),
                    swatch: Mood::from_name(o).map(|m| format!("{}{:<12}", p.primary.fg(), m.kaomoji())).unwrap_or(format!("{:<12}", "")),
                    desc: if *o == "auto" { "follow your commands and the clock".into() } else { "for the next hour".into() },
                })
                .collect();
            let cur = state
                .mood_override
                .as_ref()
                .filter(|(_, until)| *until > now)
                .and_then(|(m, _)| opts.iter().position(|o| o == m))
                .or(Some(0));
            let preview = |i: usize| {
                let m = Mood::from_name(opts[i]).unwrap_or_else(|| crate::rpg::mood(&State::load(), time::local(now).hour, now));
                graphics::halfblock(&sprites::render(m, &theme, 16)).into_iter().map(|l| format!("    {l}")).collect()
            };
            match crate::picker::choose("Mood", &items, cur, &preview, &|_| theme.clone()) {
                Ok(Some(i)) => Some(opts[i].to_string()),
                Ok(None) => return,
                Err(e) => die(e),
            }
        }
        None => die("usage: lyraline mood <auto|idle|happy|hyped|shocked|sleepy>"),
    };
    let choice = choice.unwrap();
    if choice == "auto" {
        state.mood_override = None;
        state.save();
        println!("{}✓{RESET} {} follows your commands again.", p.success.fg(), cfg.mascot.name);
        return;
    }
    let Some(m) = Mood::from_name(&choice) else { die(format!("unknown mood '{choice}' (auto, idle, happy, hyped, shocked, sleepy)")) };
    state.mood_override = Some((m.name().into(), now + 3600));
    state.save();
    println!("{}✓{RESET} {} is {} {} for the next hour. /mood auto undoes it.", p.success.fg(), cfg.mascot.name, m.name(), m.kaomoji());
}

fn companion_preview(c: Option<&companion::Companion>, t: &Theme, mood: Mood) -> Vec<String> {
    let p = &t.colors;
    match c {
        None => vec![format!("    {}Just Lyra, flying solo.{RESET}", p.muted.fg())],
        Some(c) => {
            let art = graphics::halfblock(&c.pixels(t));
            let mut out = Vec::new();
            for (i, l) in art.iter().enumerate() {
                let side = match i {
                    1 => format!("{}{BOLD}{}{RESET}  {}{}", p.secondary.fg(), c.name, p.primary.fg(), c.face),
                    2 => format!("{}{}", p.muted.fg(), c.blurb),
                    3 => format!("{}“{}”", p.text.fg(), c.quip(mood, 3)),
                    _ => String::new(),
                };
                out.push(format!("    {l}   {side}{RESET}"));
            }
            out
        }
    }
}

pub fn companion(cfg: &Config, name: Option<String>) {
    let theme = cfg.theme();
    let p = &theme.colors;
    let mut ids: Vec<&str> = companion::ALL.iter().map(|c| c.id).collect();
    ids.push("none");
    let choice = match name {
        Some(n) => n,
        None if interactive() => {
            let items: Vec<crate::picker::Item> = ids
                .iter()
                .map(|id| {
                    let c = companion::find(id);
                    crate::picker::Item {
                        label: c.map(|c| c.name.to_string()).unwrap_or("None".into()),
                        swatch: format!("{}{:<10}", p.secondary.fg(), c.map(|c| c.face).unwrap_or("")),
                        desc: c.map(|c| c.blurb.to_string()).unwrap_or("Lyra on her own".into()),
                    }
                })
                .collect();
            let cur = ids.iter().position(|i| *i == cfg.mascot.companion);
            let preview = |i: usize| companion_preview(companion::find(ids[i]), &theme, Mood::Happy);
            match crate::picker::choose("Companion", &items, cur, &preview, &|_| theme.clone()) {
                Ok(Some(i)) => ids[i].to_string(),
                Ok(None) => return,
                Err(e) => die(e),
            }
        }
        None => {
            for l in companion_preview(companion::find(&cfg.mascot.companion), &theme, Mood::Happy) {
                println!("{l}");
            }
            return;
        }
    };
    if !ids.contains(&choice.as_str()) {
        die(format!("no companion '{choice}' (byte, pixel, kit, none)"));
    }
    let mut mascot = toml::Table::new();
    if let Ok(src) = std::fs::read_to_string(Config::path()) {
        if let Ok(t) = src.parse::<toml::Table>() {
            if let Some(toml::Value::Table(m)) = t.get("mascot") {
                mascot = m.clone();
            }
        }
    }
    mascot.insert("companion".into(), toml::Value::String(choice.clone()));
    if let Err(e) = Config::set_value("mascot", toml::Value::Table(mascot)) {
        die(e);
    }
    let who = companion::find(&choice).map(|c| format!("{} {}", c.name, c.face)).unwrap_or("No companion".into());
    println!("{}✓{RESET} {who} it is.", p.success.fg());
}

// ── Game screens ────────────────────────────────────────────────────────────

pub fn achievements(cfg: &Config) {
    let theme = cfg.theme();
    let p = &theme.colors;
    let s = State::load();
    let has = |a: &game::Achievement| s.achievements.contains_key(a.id);
    let got = ACHIEVEMENTS.iter().filter(|a| has(a)).count();
    let tiers: Vec<String> = game::Tier::ALL
        .iter()
        .map(|t| {
            let n = ACHIEVEMENTS.iter().filter(|a| a.tier == *t && has(a)).count();
            format!("{}{} {n}{RESET}", t.color().fg(), t.glyph())
        })
        .collect();
    println!(
        "\n  {}{BOLD}Achievements{RESET}  {}{got}/{} unlocked{RESET}   {}\n",
        p.primary.fg(),
        p.muted.fg(),
        ACHIEVEMENTS.len(),
        tiers.join("  ")
    );
    let mut hidden = 0;
    for a in ACHIEVEMENTS {
        match s.achievements.get(a.id) {
            Some(at) => {
                let d = time::local(*at);
                println!(
                    "  {}{}{RESET} {}{BOLD}{:<20}{RESET}{}{:<42}{RESET}{}{}{RESET}",
                    a.tier.color().fg(),
                    a.tier.glyph(),
                    p.text.fg(),
                    a.name,
                    p.text.fg(),
                    a.desc,
                    p.muted.fg(),
                    d.date_key()
                );
            }
            None if a.secret => hidden += 1,
            None => println!("  {}{} {:<20}{}{RESET}", p.muted.fg(), a.tier.glyph(), a.name, a.desc),
        }
    }
    if hidden > 0 {
        println!("  {}? {:<20}{hidden} secret achievement{} left to find{RESET}", p.muted.fg(), "???", if hidden == 1 { "" } else { "s" });
    }
    let legend: Vec<String> = game::Tier::ALL.iter().map(|t| format!("{} {}", t.glyph(), t.name())).collect();
    println!("\n  {}{}{RESET}\n", p.muted.fg(), legend.join("   "));
}

pub fn quest_line(s: &State, now: i64, t: &Theme) -> String {
    let p = &t.colors;
    let today = time::local(now).date_key();
    let q = game::quest_for(&today);
    let day = s.daily.get(&today).cloned().unwrap_or_default();
    let n = q.progress(&day).min(q.target);
    if day.quest_done {
        return format!("{}✔ {}{RESET}  {}done · +{}xp{RESET}", p.success.fg(), q.text(), p.muted.fg(), game::QUEST_XP);
    }
    let w = 10;
    let fill = (n as usize * w / q.target.max(1) as usize).min(w);
    format!(
        "{}{}{RESET}  {}{}{}{}{RESET}  {}{n}/{} · +{}xp{RESET}",
        p.text.fg(),
        q.text(),
        p.accent.fg(),
        "▰".repeat(fill),
        p.surface.lighten(0.15).fg(),
        "▱".repeat(w - fill),
        p.muted.fg(),
        q.target,
        game::QUEST_XP
    )
}

pub fn quest(cfg: &Config, now: i64) {
    let theme = cfg.theme();
    let p = &theme.colors;
    let s = State::load();
    println!("\n  {}{BOLD}Today's quest{RESET}\n", p.primary.fg());
    println!("  {}\n", quest_line(&s, now, &theme));
    println!("  {}A new quest every day. {} done so far.{RESET}\n", p.muted.fg(), s.quests_done);
}

pub fn recap(cfg: &Config, png: Option<std::path::PathBuf>, now: i64) {
    let theme = cfg.theme();
    let s = State::load();
    let w = Week::collect(&s, now, 0);
    match png {
        Some(path) => match std::fs::write(&path, recap::png(&w, &theme, &cfg.mascot.name)) {
            Ok(()) => println!("wrote {}", path.display()),
            Err(e) => die(format!("{}: {e}", path.display())),
        },
        None => recap::print(&w, &theme, &cfg.mascot.name),
    }
}

// ── Utility ─────────────────────────────────────────────────────────────────

pub fn ask(cfg: &Config, words: Vec<String>, suggest_to: Option<std::path::PathBuf>) {
    use std::io::Read;
    let theme = cfg.theme();
    let p = &theme.colors;
    let piped = if terminal_caps::stdin_is_tty() {
        None
    } else {
        let mut s = String::new();
        let _ = std::io::stdin().read_to_string(&mut s);
        Some(s).filter(|s| !s.trim().is_empty())
    };
    let state = State::load();
    let question = words.join(" ");
    let fix = matches!(crate::ai::mode(&question), crate::ai::Mode::Fix(_));
    if fix && state.last_status == 0 && piped.is_none() && cfg.ai.enabled {
        die(format!("your last command (`{}`) worked: nothing to fix. Pipe an error in: cmd 2>&1 | lyraline ask fix", state.last_cmd));
    }
    if terminal_caps::stdout_is_tty() {
        eprint!("{}{} is thinking…{RESET}\r", p.muted.fg(), cfg.mascot.name);
    }
    let res = crate::ai::ask(cfg, &question, &state, piped);
    if terminal_caps::stdout_is_tty() {
        eprint!("\x1b[2K\r");
    }
    match res {
        Ok(text) => {
            println!("\n{}{BOLD}{}{RESET} {}{}{RESET}", p.primary.fg(), cfg.mascot.name, p.primary.fg(), Mood::Happy.kaomoji());
            for l in text.lines() {
                println!("  {}{l}{RESET}", p.text.fg());
            }
            println!();
            if fix {
                if let (Some(cmd), Some(path)) = (crate::ai::suggested_command(&text), suggest_to) {
                    let _ = std::fs::write(path, cmd);
                }
            }
        }
        Err(e) => die(e),
    }
}

pub fn config(edit: bool) {
    let path = Config::path();
    if !edit {
        println!("{}", path.display());
        return;
    }
    if !path.exists() {
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(&path, format!("theme = \"{}\"\n", Config::load().theme));
    }
    let editor = std::env::var("VISUAL").or_else(|_| std::env::var("EDITOR")).unwrap_or_else(|_| "vi".into());
    let mut parts = editor.split_whitespace();
    let bin = parts.next().unwrap_or("vi");
    let status = std::process::Command::new(bin).args(parts).arg(&path).status();
    if let Err(e) = status {
        die(format!("could not start {bin}: {e} (set $EDITOR)"));
    }
}

pub fn list_commands(cfg: &Config) {
    let theme = cfg.theme();
    let p = &theme.colors;
    println!("\n  {}{BOLD}Slash commands{RESET}\n", p.primary.fg());
    for (name, _, desc) in SLASH {
        println!("  {}{BOLD}/{name:<14}{RESET}{}{desc}{RESET}", p.secondary.fg(), p.muted.fg());
    }
    println!("  {}{BOLD}/{:<14}{RESET}{}reload LyraLine in this shell after an update{RESET}", p.secondary.fg(), "reload", p.muted.fg());
    println!("\n  {}Everything else: lyraline --help{RESET}\n", p.muted.fg());
}

pub fn animate(cfg: &Config, what: Option<String>) {
    let theme = cfg.theme();
    let buddy = companion::find(&cfg.mascot.companion);
    let all = ["levelup", "achievement", "quest", "star", "walk", "wave", "eq"];
    let list: Vec<&str> = match what.as_deref() {
        None | Some("all") => all.to_vec(),
        Some(w) if all.contains(&w) => vec![w],
        Some(w) => die(format!("unknown animation '{w}' ({})", all.join(", "))),
    };
    for w in list {
        let ev = match w {
            "levelup" => anim::Event::LevelUp(State::load().level() + 1),
            "achievement" => anim::Event::Achievement { name: "Night Owl".into(), desc: "Push between midnight and 4 am".into() },
            "quest" => anim::Event::Quest("Make 3 commits".into()),
            "star" => anim::Event::Ambient(0),
            "walk" => anim::Event::Ambient(1),
            "wave" => anim::Event::Ambient(2),
            _ => anim::Event::Ambient(3),
        };
        if let Err(e) = anim::play(&ev, &theme, buddy, 0x9e37_79b9) {
            die(format!("no terminal to draw on ({e})"));
        }
    }
}

/// Mascot preview honours today's outfit unless one is asked for.
pub fn outfit_arg(cfg: &Config, s: Option<&str>, now: i64) -> Look {
    let outfit = match s {
        None => Outfit::today(cfg, now),
        Some("none") => Outfit::None,
        Some("santa") => Outfit::Santa,
        Some("witch") => Outfit::Witch,
        Some("party") => Outfit::Party,
        Some("sakura") => Outfit::Sakura,
        Some(o) => die(format!("unknown outfit '{o}' (none, santa, witch, party, sakura)")),
    };
    Look { blink: false, outfit }
}
