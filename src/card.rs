//! `lyraline card`: an SVG profile card (Lyra, level, streak, achievements)
//! for a GitHub profile README, optionally committed to your profile repo.

use crate::color::Rgb;
use crate::config::{Config, Theme};
use crate::game::{Tier, ACHIEVEMENTS};
use crate::graphics::Pixels;
use crate::rpg::{Mood, State};
use std::fmt::Write as _;
use std::process::{Command, Stdio};

pub const FILE: &str = "lyraline-card.svg";
const W: u32 = 640;
const H: u32 = 220;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// Pixel art as SVG rects, merging horizontal runs of one colour.
fn sprite(p: &Pixels, x0: u32, y0: u32, px: u32) -> String {
    let mut out = String::new();
    for (y, row) in p.iter().enumerate() {
        let mut x = 0;
        while x < row.len() {
            let Some(c) = row[x] else {
                x += 1;
                continue;
            };
            let start = x;
            while x < row.len() && row[x] == Some(c) {
                x += 1;
            }
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{px}" fill="{}"/>"#,
                x0 + start as u32 * px,
                y0 + y as u32 * px,
                (x - start) as u32 * px,
                hex(c)
            );
        }
    }
    out
}

pub fn svg(cfg: &Config, theme: &Theme, s: &State, today: &str) -> String {
    let p = &theme.colors;
    let (_, _, frac) = s.progress();
    let mood = if s.current_streak(today) >= 3 || s.combo >= 10 { Mood::Hyped } else { Mood::Happy };
    let art = crate::sprites::render(mood, theme, 48);
    let px = 3;
    let art_h = art.len() as u32 * px;
    let art_w = art.first().map(|r| r.len()).unwrap_or(0) as u32 * px;
    let art_y = (H.saturating_sub(art_h)) / 2;

    let tiers: Vec<String> = Tier::ALL
        .iter()
        .map(|t| {
            let n = ACHIEVEMENTS.iter().filter(|a| a.tier == *t && s.achievements.contains_key(a.id)).count();
            format!(r#"<tspan fill="{}">{} {n}</tspan>"#, hex(t.color()), t.glyph())
        })
        .collect();
    let got = s.achievements.len().min(ACHIEVEMENTS.len());
    let latest = s
        .achievements
        .iter()
        .max_by_key(|(_, at)| **at)
        .and_then(|(id, _)| crate::game::achievement(id))
        .map(|a| a.name)
        .unwrap_or("none yet");
    let streak = s.current_streak(today);

    let x = 36 + art_w + 28;
    let bar_w = W - x - 36;
    let filled = (bar_w as f32 * frac).round() as u32;
    let font = "ui-monospace,SFMono-Regular,Menlo,Consolas,monospace";
    let row = |y: u32, label: &str, value: String| {
        format!(
            r#"<text x="{x}" y="{y}" font-size="13" fill="{}">{label}</text><text x="{}" y="{y}" font-size="13" fill="{}">{value}</text>"#,
            hex(p.muted),
            x + 112,
            hex(p.text)
        )
    };

    let mut out = String::new();
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="{font}" role="img" aria-label="{name}: level {lv}">"#,
        name = esc(&cfg.mascot.name),
        lv = s.level()
    );
    let _ = write!(
        out,
        r#"<defs><linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient><linearGradient id="xp" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient></defs>"#,
        hex(p.void),
        hex(p.void.mix(p.surface, 0.6)),
        hex(p.primary),
        hex(p.warm.unwrap_or(p.accent))
    );
    let _ = write!(out, r#"<rect x="1" y="1" width="{}" height="{}" rx="14" fill="url(#bg)" stroke="{}" stroke-width="2"/>"#, W - 2, H - 2, hex(p.primary.mix(p.void, 0.4)));
    let _ = write!(out, r#"<g shape-rendering="crispEdges">{}</g>"#, sprite(&art, 36, art_y, px));
    let _ = write!(
        out,
        r#"<text x="{x}" y="46" font-size="22" font-weight="bold" fill="{}">{}</text><text x="{}" y="46" font-size="22" font-weight="bold" fill="{}" text-anchor="end">LV {}</text>"#,
        hex(p.primary),
        esc(&cfg.mascot.name),
        W - 36,
        hex(p.accent),
        s.level()
    );
    let _ = write!(
        out,
        r#"<rect x="{x}" y="60" width="{bar_w}" height="8" rx="4" fill="{}"/><rect x="{x}" y="60" width="{filled}" height="8" rx="4" fill="url(#xp)"/>"#,
        hex(p.surface)
    );
    let _ = write!(out, r#"<text x="{}" y="86" font-size="11" fill="{}" text-anchor="end">{} xp total</text>"#, W - 36, hex(p.muted), s.xp);
    out += &row(110, "streak", format!("{streak} days  (best {})", s.best_streak));
    out += &row(132, "best combo", format!("{}x", s.best_combo));
    out += &row(154, "commits", format!("{}  ·  {} pushes", s.commits, s.pushes));
    out += &row(176, "achievements", format!("{got}/{}  {}", ACHIEVEMENTS.len(), tiers.join(" ")));
    out += &row(198, "latest", esc(latest));
    let _ = write!(out, r#"<text x="{}" y="{}" font-size="9" fill="{}" text-anchor="end">LyraLine</text>"#, W - 14, H - 10, hex(p.muted));
    out += "</svg>\n";
    out
}

fn gh(args: &[&str]) -> Result<String, String> {
    let o = Command::new("gh")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "the GitHub CLI (gh) isn't installed: https://cli.github.com".to_string())?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&o.stderr).trim().to_string())
    }
}

/// Commit the card to `repo` (default: your profile repo, `login/login`).
/// Returns the repo it went to.
pub fn publish(svg: &str, repo: Option<&str>) -> Result<String, String> {
    let repo = match repo.filter(|r| !r.is_empty()) {
        Some(r) => r.to_string(),
        None => {
            let login = gh(&["api", "user", "-q", ".login"]).map_err(|e| format!("gh isn't signed in ({e}). Run: gh auth login"))?;
            format!("{login}/{login}")
        }
    };
    let path = format!("repos/{repo}/contents/{FILE}");
    // The current file's sha, if there is one; unchanged content needs no commit.
    let current = gh(&["api", &path, "-q", ".sha + \" \" + .content"]).ok();
    let encoded = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, svg.as_bytes());
    let mut args = vec!["api".to_string(), "-X".into(), "PUT".into(), path.clone()];
    if let Some(cur) = &current {
        let (sha, content) = cur.split_once(' ').unwrap_or((cur, ""));
        if content.replace('\n', "") == encoded {
            return Ok(repo);
        }
        args.extend(["-f".into(), format!("sha={sha}")]);
    }
    args.extend(["-f".into(), "message=Update LyraLine card".into(), "-f".into(), format!("content={encoded}"), "--silent".into()]);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    gh(&refs).map_err(|e| {
        if e.contains("Not Found") {
            format!("couldn't write to {repo}: it doesn't exist or you can't push to it. Create it on GitHub (a repo named after your username is your profile), or pass --repo owner/name")
        } else {
            format!("couldn't update {repo}: {e}")
        }
    })?;
    Ok(repo)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_names_and_merges_runs() {
        assert_eq!(esc("<Lyra & co>"), "&lt;Lyra &amp; co&gt;");
        let c = Some(Rgb(1, 2, 3));
        let s = sprite(&vec![vec![c, c, None, c]], 0, 0, 2);
        assert_eq!(s.matches("<rect").count(), 2);
        assert!(s.contains(r#"width="4""#));
    }

    #[test]
    fn card_is_well_formed() {
        let cfg = Config::default();
        let s = State::default();
        let out = svg(&cfg, &cfg.theme(), &s, "2026-12-14");
        assert!(out.starts_with("<svg") && out.trim_end().ends_with("</svg>"));
        assert!(out.contains("LV 1"));
        assert_eq!(out.matches("<text").count(), out.matches("</text>").count());
    }
}
