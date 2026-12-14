use crate::color::{Rgb, BOLD, RESET};
use crate::config::{Config, IconSet, Theme};
use crate::rpg::{self, Mood, Outcome, State};
use crate::segments::{git::GitInfo, system::format_duration, Collected};
use crate::shell::Shell;
use std::path::Path;

pub struct Ctx<'a> {
    pub cwd: &'a Path,
    pub status: i32,
    pub duration_ms: u64,
    pub jobs: u32,
    pub shell: Shell,
}

pub struct Icons {
    pub sep: &'static str,
    pub cap_l: &'static str,
    pub cap_r: &'static str,
    pub folder: &'static str,
    pub branch: &'static str,
    pub clock: &'static str,
    pub cross: &'static str,
    pub gear: &'static str,
    pub heart: &'static str,
    pub heart_empty: &'static str,
    pub fire: &'static str,
    /// Day streak marker.
    pub calendar: &'static str,
    pub star: &'static str,
    pub stale: &'static str,
    pub nerd: bool,
}

impl Icons {
    pub fn new(set: IconSet) -> Icons {
        match set {
            IconSet::Nerd => Icons {
                // Pills: segments butt together, rounded caps only at the ends.
                sep: "",
                cap_l: "\u{e0b6}",
                cap_r: "\u{e0b4}",
                folder: "\u{f07b} ",
                branch: "\u{e0a0} ",
                clock: "\u{f017} ",
                cross: "\u{f00d} ",
                gear: "\u{f013} ",
                heart: "\u{f004}",
                heart_empty: "\u{f08a}",
                fire: "\u{f0238} ",
                calendar: "\u{f274} ",
                star: "\u{f005}",
                stale: " \u{f051f}",
                nerd: true,
            },
            IconSet::Plain => Icons {
                sep: "",
                cap_l: "",
                cap_r: "",
                folder: "",
                branch: "git:",
                clock: "",
                cross: "x ",
                gear: "jobs:",
                heart: "♥",
                heart_empty: "♡",
                fire: "",
                calendar: "",
                star: "*",
                stale: " ~",
                nerd: false,
            },
        }
    }
}

struct Seg {
    bg: Rgb,
    fg: Rgb,
    text: String,
    bold: bool,
}

pub fn xp_bar(frac: f32, width: usize, full: char, empty: char) -> String {
    let n = ((frac.clamp(0.0, 1.0) * width as f32).round() as usize).min(width);
    std::iter::repeat(full).take(n).chain(std::iter::repeat(empty).take(width - n)).collect()
}

/// `~/…/a/b/c` style. Inside a repo the repo name anchors the path.
pub fn short_dir(cwd: &Path, home: &Path, repo: Option<&Path>, depth: usize) -> String {
    let (prefix, rest): (String, std::path::PathBuf) = if let Some(root) = repo {
        let name = root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        (name, cwd.strip_prefix(root).unwrap_or(Path::new("")).to_path_buf())
    } else if let Ok(r) = cwd.strip_prefix(home) {
        ("~".into(), r.to_path_buf())
    } else {
        (String::new(), cwd.to_path_buf())
    };
    let comps: Vec<String> = rest
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    let depth = depth.max(1);
    if comps.len() > depth {
        let tail = comps[comps.len() - depth..].join("/");
        if prefix.is_empty() { format!("…/{tail}") } else { format!("{prefix}/…/{tail}") }
    } else if comps.is_empty() {
        if prefix.is_empty() { "/".into() } else { prefix }
    } else if prefix.is_empty() {
        format!("/{}", comps.join("/"))
    } else {
        format!("{prefix}/{}", comps.join("/"))
    }
}

fn git_text(g: &GitInfo, ic: &Icons) -> String {
    let mut s = format!(" {}{}", ic.branch, g.branch);
    if let Some(st) = &g.status {
        let mut add = |sym: &str, n: u32| {
            if n > 0 {
                s.push_str(&format!(" {sym}{n}"));
            }
        };
        add("⇡", st.ahead);
        add("⇣", st.behind);
        add("+", st.staged);
        add("!", st.unstaged);
        add("?", st.untracked);
        add("✘", st.conflicts);
    }
    if g.stale {
        s.push_str(ic.stale);
    }
    s.push(' ');
    s
}

fn powerline(segs: &[Seg], sh: Shell, ic: &Icons) -> String {
    let mut o = String::new();
    let Some(first) = segs.first() else { return o };
    o += &sh.wrap(&format!("{RESET}{}", first.bg.fg()));
    o += ic.cap_l;
    for (i, s) in segs.iter().enumerate() {
        let bold = if s.bold { BOLD } else { "" };
        o += &sh.wrap(&format!("{}{}{bold}", s.bg.bg(), s.fg.fg()));
        o += &sh.text(&s.text);
        match segs.get(i + 1) {
            Some(n) => {
                o += &sh.wrap(&format!("{RESET}{}{}", n.bg.bg(), s.bg.fg()));
                o += ic.sep;
            }
            None => {
                o += &sh.wrap(&format!("{RESET}{}", s.bg.fg()));
                o += ic.cap_r;
                o += &sh.wrap(RESET);
            }
        }
    }
    o
}

#[allow(clippy::too_many_arguments)]
pub fn render(
    ctx: &Ctx,
    cfg: &Config,
    theme: &Theme,
    state: &State,
    outcome: Option<&Outcome>,
    mood: Mood,
    col: &Collected,
    now_hm: (u32, u32),
) -> String {
    let sh = ctx.shell;
    let p = &theme.colors;
    let ic = Icons::new(cfg.icons);
    let mut segs = Vec::new();

    // 1. Mascot + level
    let (_, _, frac) = state.progress();
    let leveled = outcome.and_then(|o| o.level_up).is_some();
    let (mbg, mfg) = match mood {
        _ if leveled => (p.accent, p.void),
        Mood::Shocked => (p.danger, p.void),
        Mood::Happy | Mood::Hyped => (p.primary, p.void),
        Mood::Idle => (p.hair2.unwrap_or(p.primary.darken(0.3)), p.text),
        Mood::Sleepy => (p.surface.lighten(0.15), p.text),
    };
    segs.push(Seg {
        bg: mbg,
        fg: mfg,
        text: format!(
            " {} LV{} {} ",
            outcome.and_then(|o| o.reaction.as_ref()).map(|r| r.face).unwrap_or(mood.kaomoji()),
            state.level(),
            xp_bar(frac, 5, '▰', '▱')
        ),
        bold: true,
    });

    // 2. Directory
    let repo_root = col.git.as_ref().map(|g| g.repo.workdir.as_path());
    let dir = short_dir(ctx.cwd, &crate::config::home_dir(), repo_root, cfg.prompt.dir_depth);
    segs.push(Seg { bg: p.surface, fg: p.text, text: format!(" {}{} ", ic.folder, dir), bold: false });

    // 3. Git
    if let Some(g) = &col.git {
        let dirty = g.status.as_ref().map(|s| s.dirty()).unwrap_or(false);
        segs.push(Seg {
            bg: if dirty { p.warm.unwrap_or(p.accent) } else { p.secondary },
            fg: p.void,
            text: git_text(g, &ic),
            bold: false,
        });
    }

    // 4. Stack + AI agents
    if !col.stack.is_empty() {
        let items: Vec<String> = col
            .stack
            .iter()
            .map(|b| {
                let icon = if ic.nerd { b.tech.nerd() } else { b.tech.plain() };
                match &b.detail {
                    Some(d) => format!("{icon} {d}"),
                    None => icon.to_string(),
                }
            })
            .collect();
        segs.push(Seg {
            bg: p.surface.mix(p.secondary, 0.18),
            fg: p.secondary,
            text: format!(" {} ", items.join("  ")),
            bold: false,
        });
    }

    // 5. Duration
    if ctx.duration_ms >= cfg.prompt.min_duration_ms {
        segs.push(Seg {
            bg: p.surface.mix(p.accent, 0.25),
            fg: p.accent,
            text: format!(" {}{} ", ic.clock, format_duration(ctx.duration_ms)),
            bold: false,
        });
    }

    // 6. Exit status
    if ctx.status != 0 && !rpg::is_neutral(ctx.status) {
        segs.push(Seg { bg: p.danger, fg: p.void, text: format!(" {}{} ", ic.cross, ctx.status), bold: true });
    }

    // 7. Background jobs
    if ctx.jobs > 0 {
        segs.push(Seg { bg: p.muted, fg: p.text, text: format!(" {}{} ", ic.gear, ctx.jobs), bold: false });
    }

    // 8. Clock
    if cfg.prompt.show_time {
        segs.push(Seg {
            bg: p.surface,
            fg: p.muted,
            text: format!(" {:02}:{:02} ", now_hm.0, now_hm.1),
            bold: false,
        });
    }

    let mut out = String::new();
    if cfg.prompt.add_newline {
        out += "\n";
    }
    out += &sh.wrap(&p.muted.fg());
    out += "╭─";
    out += &powerline(&segs, sh, &ic);
    out += "\n";

    // Line 2: HP hearts, combo / level-up callouts, XP gain, prompt char.
    out += &sh.wrap(&format!("{RESET}{}", p.muted.fg()));
    out += "╰─ ";
    let (filled, total) = state.hearts();
    out += &sh.wrap(&p.primary.fg());
    out += &ic.heart.repeat(filled);
    out += &sh.wrap(&p.muted.fg());
    out += &ic.heart_empty.repeat(total - filled);
    out += " ";
    // Day streak, once it's worth protecting.
    let streak = state.current_streak(&crate::time::local(crate::time::now_secs()).date_key());
    if streak >= 3 {
        out += &sh.wrap(&p.warm.unwrap_or(p.accent).fg());
        out += &sh.text(&format!("{}{streak}d ", ic.calendar));
    }

    if let Some(o) = outcome {
        if let Some(l) = o.level_up {
            out += &sh.wrap(&format!("{BOLD}{}", p.accent.fg()));
            out += &sh.text(&format!("{0} LEVEL UP! → LV{l} {0} ", ic.star));
        } else if let Some(a) = o.unlocked.first().and_then(|id| crate::game::achievement(id)) {
            out += &sh.wrap(&format!("{BOLD}{}", a.tier.color().fg()));
            let icon = if ic.nerd { "\u{f091}" } else { a.tier.glyph() };
            let what = if a.secret { "SECRET UNLOCKED" } else { "UNLOCKED" };
            out += &sh.text(&format!("{icon} {what}: {} ", a.name));
        } else if let Some(q) = &o.quest_done {
            out += &sh.wrap(&format!("{BOLD}{}", p.success.fg()));
            out += &sh.text(&format!("QUEST CLEAR! {q} (+{}xp) ", crate::game::QUEST_XP));
        } else if let Some(d) = o.streak_up {
            out += &sh.wrap(&format!("{BOLD}{}", p.warm.unwrap_or(p.accent).fg()));
            out += &sh.text(&format!("{}DAY {d} STREAK! ", ic.calendar));
        } else if o.failed && o.kind == rpg::Kind::Test {
            out += &sh.wrap(&format!("{BOLD}{}", p.danger.fg()));
            out += "CRITICAL HIT! tests failed ";
        } else if let Some(r) = &o.reaction {
            out += &sh.wrap(&format!("{}", p.secondary.fg()));
            out += &sh.text(&format!("“{}” ", r.line));
        } else if let Some(n) = o.combo_broken {
            out += &sh.wrap(&p.danger.fg());
            out += &sh.text(&format!("combo broken ({n}x) "));
        } else if let Some(label) = rpg::combo_label(o.combo) {
            out += &sh.wrap(&format!("{BOLD}{}", p.accent.fg()));
            out += &sh.text(&format!("{}{}x {} ", ic.fire, o.combo, label));
        }
        if o.xp > 0 && o.level_up.is_none() && o.quest_done.is_none() {
            let tag = o.kind.label();
            out += &sh.wrap(&format!("{RESET}{}", p.success.fg()));
            out += &sh.text(&if tag.is_empty() { format!("+{}xp ", o.xp) } else { format!("+{}xp {tag} ", o.xp) });
        }
    }

    let arrow = if ctx.status == 0 || rpg::is_neutral(ctx.status) { p.success } else { p.danger };
    out += &sh.wrap(&format!("{RESET}{BOLD}{}", arrow.fg()));
    out += "❯";
    out += &sh.wrap(RESET);
    out += " ";
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn dir_shortening() {
        let home = PathBuf::from("/Users/a");
        assert_eq!(short_dir(Path::new("/Users/a"), &home, None, 3), "~");
        assert_eq!(short_dir(Path::new("/Users/a/x/y"), &home, None, 3), "~/x/y");
        assert_eq!(short_dir(Path::new("/Users/a/1/2/3/4"), &home, None, 3), "~/…/2/3/4");
        assert_eq!(short_dir(Path::new("/etc"), &home, None, 3), "/etc");
        let repo = PathBuf::from("/Users/a/code/LyraLine");
        assert_eq!(short_dir(Path::new("/Users/a/code/LyraLine/src"), &home, Some(&repo), 3), "LyraLine/src");
        assert_eq!(short_dir(&repo, &home, Some(&repo), 3), "LyraLine");
    }

    #[test]
    fn bars() {
        assert_eq!(xp_bar(0.6, 5, '▰', '▱'), "▰▰▰▱▱");
        assert_eq!(xp_bar(1.5, 3, '#', '.'), "###");
    }
}
