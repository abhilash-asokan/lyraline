use crate::config::data_dir;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

const RECENT: usize = 5;
const KEEP_DAYS: usize = 60;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Day {
    pub cmds: u32,
    pub xp: u32,
    pub commits: u32,
    pub fails: u32,
    pub pushes: u32,
    pub tests: u32,
    pub builds: u32,
    pub clean: u32,
    pub best_combo: u32,
    /// Today's quest was completed and its bonus paid.
    pub quest_done: bool,
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct State {
    pub xp: u64,
    pub commands: u64,
    pub successes: u64,
    pub failures: u64,
    pub combo: u32,
    pub best_combo: u32,
    pub commits: u64,
    pub pushes: u64,
    pub tests: u64,
    pub builds: u64,
    pub last_status: i32,
    pub last_at: i64,
    pub last_kind: Kind,
    /// Last few outcomes, newest last: drives the HP hearts.
    pub recent: Vec<bool>,
    pub daily: BTreeMap<String, Day>,
    /// Achievement id → unix time it was unlocked.
    pub achievements: BTreeMap<String, i64>,
    pub quests_done: u32,
    /// Times a failing test run was followed by a passing one.
    pub fixes: u32,
    pub last_cmd: String,
    pub last_anim_at: i64,
    /// Mood forced with `/mood`, until the given unix time.
    pub mood_override: Option<(String, i64)>,
    /// Days in a row with at least one successful command, ending on `streak_day`.
    pub streak: u32,
    pub best_streak: u32,
    pub streak_day: String,
    /// Stacks you've built or tested in (rust, swift, salesforce, …).
    pub stacks: std::collections::BTreeSet<String>,
    /// Day the profile card was last auto-published.
    pub card_day: String,
    /// Kiko's frost blade (`lyraline blade`): best score, runs, best combo.
    pub blade_best: u32,
    pub blade_runs: u32,
    pub blade_best_combo: u32,
}

#[derive(Serialize, Deserialize, Default, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Other,
    Commit,
    Push,
    Test,
    Build,
}

impl Kind {
    fn base_xp(self) -> u32 {
        match self {
            Kind::Other => 1,
            Kind::Commit => 15,
            Kind::Push => 10,
            Kind::Test => 10,
            Kind::Build => 8,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Kind::Other => "",
            Kind::Commit => "COMMIT",
            Kind::Push => "PUSH",
            Kind::Test => "TESTS",
            Kind::Build => "BUILD",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Achievement ids unlocked by this command.
    pub unlocked: Vec<&'static str>,
    /// Today's quest finished with this command (quest text).
    pub quest_done: Option<String>,
    /// Lyra's reaction to this particular command.
    pub reaction: Option<crate::game::Reaction>,
    pub xp: u32,
    pub level_up: Option<u32>,
    pub combo: u32,
    /// Size of the streak that just ended, if it was worth mourning.
    pub combo_broken: Option<u32>,
    /// The first win of the day extended a multi-day streak to this many days.
    pub streak_up: Option<u32>,
    pub kind: Kind,
    pub failed: bool,
    pub neutral: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Idle,
    Happy,
    Hyped,
    Shocked,
    Sleepy,
}

impl Mood {
    pub const ALL: [Mood; 5] = [Mood::Idle, Mood::Happy, Mood::Hyped, Mood::Shocked, Mood::Sleepy];

    pub fn name(self) -> &'static str {
        match self {
            Mood::Idle => "idle",
            Mood::Happy => "happy",
            Mood::Hyped => "hyped",
            Mood::Shocked => "shocked",
            Mood::Sleepy => "sleepy",
        }
    }

    pub fn from_name(s: &str) -> Option<Mood> {
        Mood::ALL.into_iter().find(|m| m.name() == s)
    }

    pub fn kaomoji(self) -> &'static str {
        match self {
            Mood::Idle => "(・ω・)",
            Mood::Happy => "(◕‿◕)",
            Mood::Hyped => "(★ω★)",
            Mood::Shocked => "(⊙_⊙;)",
            Mood::Sleepy => "(－ω－)zZ",
        }
    }

    pub fn quips(self) -> &'static [&'static str] {
        match self {
            Mood::Idle => &[
                "Standing by. What are we building?",
                "Terminal warmed up. Your move.",
                "Ready when you are, senpai.",
            ],
            Mood::Happy => &[
                "Clean run! Keep it going~",
                "That's the stuff. Ship it!",
                "Green across the board ✦",
            ],
            Mood::Hyped => &[
                "UNSTOPPABLE! Don't break the chain!",
                "Combo meter is overflowing!!",
                "You're on fire — literally glowing.",
            ],
            Mood::Shocked => &[
                "Critical hit! Check that stack trace.",
                "Eep — non-zero exit. We got this.",
                "Ouch. Read the error, then retry.",
            ],
            Mood::Sleepy => &[
                "It's late… commit and sleep?",
                "zzz… one more bug, then bed.",
                "Night owl mode engaged.",
            ],
        }
    }

    pub fn quip(self, seed: u64) -> &'static str {
        let q = self.quips();
        q[(seed % q.len() as u64) as usize]
    }
}

/// Exit codes that mean "the user stopped it" rather than "it failed".
pub fn is_neutral(status: i32) -> bool {
    matches!(status, 130 | 146 | 148)
}

/// Total XP required to reach `level` (level 1 starts at 0).
pub fn total_for(level: u32) -> u64 {
    let l = level as u64;
    25 * l * l.saturating_sub(1)
}

/// Bonus XP for the first win of a streak day: +2 per day, capped at +20.
pub fn streak_bonus(days: u32) -> u32 {
    days.min(10) * 2
}

pub fn level_for(xp: u64) -> u32 {
    let mut l = 1;
    while total_for(l + 1) <= xp {
        l += 1;
    }
    l
}

/// The command's words with env assignments and wrappers skipped
/// (`FOO=1 sudo time cargo test` → `cargo test`), the program without its path.
fn tokens(cmd: &str) -> Vec<&str> {
    let mut toks: Vec<&str> = cmd.split_whitespace().collect();
    while let Some(t) = toks.first() {
        if t.contains('=') || matches!(*t, "sudo" | "time" | "command" | "nice" | "env") {
            toks.remove(0);
        } else {
            break;
        }
    }
    if let Some(f) = toks.first_mut() {
        *f = f.rsplit('/').next().unwrap_or(f);
    }
    toks
}

/// Which tech stack a build or test command belongs to.
pub fn stack_of(cmd: &str) -> Option<&'static str> {
    Some(match *tokens(cmd).first()? {
        "cargo" => "rust",
        "go" => "go",
        "swift" | "xcodebuild" => "swift",
        "npm" | "pnpm" | "yarn" | "bun" | "deno" | "jest" | "vitest" => "javascript",
        "pytest" => "python",
        "rspec" => "ruby",
        "phpunit" => "php",
        "dotnet" => "dotnet",
        "mix" => "elixir",
        "gradle" | "gradlew" | "mvn" => "jvm",
        "sf" | "sfdx" => "salesforce",
        "docker" => "docker",
        _ => return None,
    })
}

pub fn classify(cmd: &str) -> Kind {
    let toks = tokens(cmd);
    let Some(&first) = toks.first() else { return Kind::Other };
    let rest = &toks[1..];
    let has = |w: &str| rest.iter().any(|t| *t == w);

    match first {
        "git" => match rest.first().copied() {
            Some("commit") => Kind::Commit,
            Some("push") => Kind::Push,
            _ => Kind::Other,
        },
        "pytest" | "jest" | "vitest" | "rspec" | "phpunit" => Kind::Test,
        "cargo" | "go" | "swift" | "npm" | "pnpm" | "yarn" | "bun" | "deno" | "dotnet" | "mix" | "make"
        | "gradle" | "gradlew" | "mvn" | "xcodebuild" => {
            if has("test") || has("t") && first == "cargo" {
                Kind::Test
            } else if has("build") || has("b") && first == "cargo" || first == "make" || first == "xcodebuild"
                || has("package") && first == "mvn"
            {
                Kind::Build
            } else {
                Kind::Other
            }
        }
        "sf" | "sfdx" => {
            if has("test") {
                Kind::Test
            } else if has("deploy") {
                Kind::Build
            } else {
                Kind::Other
            }
        }
        "docker" if has("build") => Kind::Build,
        _ => Kind::Other,
    }
}

pub fn mood(state: &State, hour: u32, now: i64) -> Mood {
    if let Some((m, until)) = &state.mood_override {
        if now < *until {
            if let Some(m) = Mood::from_name(m) {
                return m;
            }
        }
    }
    let recent_fail = state.last_status != 0 && !is_neutral(state.last_status) && now - state.last_at < 15 * 60;
    if recent_fail {
        Mood::Shocked
    } else if hour < 5 {
        Mood::Sleepy
    } else if state.combo >= 10 {
        Mood::Hyped
    } else if state.combo >= 3 || (state.last_status == 0 && state.last_kind != Kind::Other) {
        Mood::Happy
    } else {
        Mood::Idle
    }
}

pub fn combo_label(combo: u32) -> Option<&'static str> {
    match combo {
        0..=2 => None,
        3..=4 => Some("COMBO!"),
        5..=9 => Some("NICE COMBO!"),
        10..=24 => Some("UNSTOPPABLE!"),
        25..=49 => Some("GODLIKE!"),
        _ => Some("LEGENDARY!!"),
    }
}

impl State {
    pub fn path() -> PathBuf {
        data_dir().join("state.json")
    }

    pub fn load() -> State {
        std::fs::read(Self::path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // Write-then-rename so two shells finishing at once can't corrupt the file.
        let tmp = path.with_extension(format!("json.{}", std::process::id()));
        if let Ok(bytes) = serde_json::to_vec(self) {
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    pub fn level(&self) -> u32 {
        level_for(self.xp)
    }

    /// (xp into this level, xp needed for this level, fraction)
    pub fn progress(&self) -> (u64, u64, f32) {
        let l = self.level();
        let lo = total_for(l);
        let hi = total_for(l + 1);
        let into = self.xp - lo;
        let need = hi - lo;
        (into, need, into as f32 / need as f32)
    }

    pub fn hearts(&self) -> (usize, usize) {
        let ok = self.recent.iter().filter(|b| **b).count();
        let filled = if self.recent.is_empty() { RECENT } else { ok + (RECENT - self.recent.len()) };
        (filled, RECENT)
    }

    #[cfg(test)]
    pub fn record(&mut self, status: i32, cmd: &str, now: i64, today: &str) -> Outcome {
        self.record_moment(&Moment { status, cmd, now, today, hour: 12, wday: 3, duration_ms: 0 })
    }

    /// Days in a row up to today; a streak stays alive until today ends.
    pub fn current_streak(&self, today: &str) -> u32 {
        let alive = self.streak_day == today || crate::time::prev_day(today).is_some_and(|y| self.streak_day == y);
        if alive { self.streak } else { 0 }
    }

    /// First successful command on `today`: grow the streak or start over.
    fn extend_streak(&mut self, today: &str) {
        let yesterday = crate::time::prev_day(today).unwrap_or_default();
        if self.streak_day.is_empty() {
            // Older saves have no streak yet: rebuild it from the daily log.
            let mut n = 0;
            let mut d = yesterday.clone();
            while self.daily.get(&d).is_some_and(|x| x.clean > 0) {
                n += 1;
                d = crate::time::prev_day(&d).unwrap_or_default();
            }
            self.streak = n;
            self.streak_day = yesterday.clone();
        }
        self.streak = if self.streak_day == yesterday { self.streak + 1 } else { 1 };
        self.streak_day = today.to_string();
        self.best_streak = self.best_streak.max(self.streak);
    }

    pub fn record_moment(&mut self, m: &Moment) -> Outcome {
        let (status, cmd, now) = (m.status, m.cmd, m.now);
        let kind = classify(cmd);
        if is_neutral(status) {
            return Outcome { combo: self.combo, kind, neutral: true, ..Default::default() };
        }
        let tests_were_red = self.last_kind == Kind::Test && self.last_status != 0 && !is_neutral(self.last_status);
        let fixed = kind == Kind::Test && status == 0 && tests_were_red;
        let before = self.level();
        let mut out = Outcome { kind, ..Default::default() };
        self.commands += 1;
        self.last_status = status;
        self.last_at = now;
        self.last_kind = kind;
        self.last_cmd = cmd.chars().take(500).collect();
        let mut streak_xp = 0;
        if status == 0 && self.streak_day != m.today {
            self.extend_streak(m.today);
            if self.streak >= 2 {
                out.streak_up = Some(self.streak);
                streak_xp = streak_bonus(self.streak);
            }
        }
        let day = self.daily.entry(m.today.to_string()).or_default();
        day.cmds += 1;

        if status == 0 {
            self.successes += 1;
            self.combo += 1;
            self.best_combo = self.best_combo.max(self.combo);
            day.clean += 1;
            let bonus = (self.combo / 5).min(5);
            out.xp = kind.base_xp() + bonus + streak_xp;
            match kind {
                Kind::Commit => {
                    self.commits += 1;
                    day.commits += 1;
                }
                Kind::Push => {
                    self.pushes += 1;
                    day.pushes += 1;
                }
                Kind::Test => {
                    self.tests += 1;
                    day.tests += 1;
                }
                Kind::Build => {
                    self.builds += 1;
                    day.builds += 1;
                }
                Kind::Other => {}
            }
            if fixed {
                self.fixes += 1;
            }
            if matches!(kind, Kind::Test | Kind::Build) {
                if let Some(st) = stack_of(cmd) {
                    self.stacks.insert(st.to_string());
                }
            }
        } else {
            self.failures += 1;
            day.fails += 1;
            out.failed = true;
            if self.combo >= 3 {
                out.combo_broken = Some(self.combo);
            }
            self.combo = 0;
        }
        day.best_combo = day.best_combo.max(self.combo);

        // Daily quest: a one-off bonus the first time today's target is met.
        if !day.quest_done {
            let q = crate::game::quest_for(m.today);
            if q.progress(day) >= q.target {
                day.quest_done = true;
                self.quests_done += 1;
                out.xp += crate::game::QUEST_XP;
                out.quest_done = Some(q.text());
            }
        }
        day.xp += out.xp;
        self.xp += out.xp as u64;
        out.combo = self.combo;

        self.recent.push(status == 0);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
        while self.daily.len() > KEEP_DAYS {
            let first = self.daily.keys().next().cloned().unwrap();
            self.daily.remove(&first);
        }
        let after = self.level();
        if after > before {
            out.level_up = Some(after);
        }
        out.reaction = crate::game::react(cmd, status, m.duration_ms, fixed);
        for id in crate::game::newly_unlocked(self, m, kind, fixed) {
            self.achievements.insert(id.to_string(), now);
            out.unlocked.push(id);
        }
        out
    }
}

/// One finished command, with the context achievements and reactions need.
pub struct Moment<'a> {
    pub status: i32,
    pub cmd: &'a str,
    pub now: i64,
    pub today: &'a str,
    pub hour: u32,
    /// 0 = Sunday
    pub wday: u32,
    pub duration_ms: u64,
}

#[cfg(test)]
mod tests {
    #[test]
    fn streak_grows_on_consecutive_days_only() {
        let mut s = State::default();
        let o = s.record(0, "ls", 0, "2026-12-01");
        assert_eq!((s.streak, o.streak_up), (1, None));
        s.record(0, "ls", 0, "2026-12-01"); // same day: no change
        assert_eq!(s.streak, 1);
        s.record(1, "false", 0, "2026-12-02"); // a failure doesn't count
        assert_eq!(s.streak, 1);
        let o = s.record(0, "ls", 0, "2026-12-02");
        assert_eq!((s.streak, o.streak_up), (2, Some(2)));
        assert_eq!(o.xp, 1 + streak_bonus(2));
        s.record(0, "ls", 0, "2026-12-03");
        assert_eq!(s.current_streak("2026-12-04"), 3, "alive until the day ends");
        assert_eq!(s.current_streak("2026-12-05"), 0);
        s.record(0, "ls", 0, "2026-12-05"); // missed a day
        assert_eq!((s.streak, s.best_streak), (1, 3));
    }

    #[test]
    fn streak_is_rebuilt_from_history_for_old_saves() {
        let mut s = State::default();
        for d in ["2026-11-28", "2026-11-29", "2026-11-30"] {
            s.daily.insert(d.into(), Day { cmds: 3, clean: 2, ..Default::default() });
        }
        let o = s.record(0, "ls", 0, "2026-12-01");
        assert_eq!((s.streak, o.streak_up), (4, Some(4)));
    }
    use super::*;

    #[test]
    fn level_curve() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(49), 1);
        assert_eq!(level_for(50), 2);
        assert_eq!(level_for(150), 3);
        assert_eq!(total_for(10), 2250);
    }

    #[test]
    fn classifies_commands() {
        assert_eq!(classify("git commit -m 'x'"), Kind::Commit);
        assert_eq!(classify("git push origin main"), Kind::Push);
        assert_eq!(classify("cargo test --release"), Kind::Test);
        assert_eq!(classify("RUST_LOG=1 cargo build"), Kind::Build);
        assert_eq!(classify("npm run build"), Kind::Build);
        assert_eq!(classify("npm test"), Kind::Test);
        assert_eq!(classify("sf project deploy start -o dev"), Kind::Build);
        assert_eq!(classify("sf apex run test"), Kind::Test);
        assert_eq!(classify("sudo make"), Kind::Build);
        assert_eq!(classify("ls -la"), Kind::Other);
        assert_eq!(classify(""), Kind::Other);
    }

    #[test]
    fn combo_builds_and_breaks() {
        let mut s = State::default();
        for _ in 0..4 {
            s.record(0, "ls", 100, "2026-12-14");
        }
        assert_eq!(s.combo, 4);
        let o = s.record(1, "cargo test", 100, "2026-12-14");
        assert!(o.failed);
        assert_eq!(o.combo_broken, Some(4));
        assert_eq!(s.combo, 0);
        assert_eq!(s.daily["2026-12-14"].fails, 1);
    }

    #[test]
    fn ctrl_c_is_neutral() {
        let mut s = State::default();
        s.record(0, "ls", 100, "d");
        let o = s.record(130, "sleep 100", 100, "d");
        assert!(o.neutral);
        assert_eq!(s.combo, 1);
        assert_eq!(s.commands, 1);
    }

    #[test]
    fn commit_levels_up() {
        let mut s = State { xp: 40, ..Default::default() };
        let o = s.record(0, "git commit -m hi", 100, "d");
        assert_eq!(o.xp, 15);
        assert_eq!(o.level_up, Some(2));
    }

    #[test]
    fn moods() {
        let mut s = State::default();
        assert_eq!(mood(&s, 12, 0), Mood::Idle);
        s.combo = 12;
        assert_eq!(mood(&s, 12, 0), Mood::Hyped);
        assert_eq!(mood(&s, 2, 0), Mood::Sleepy);
        s.last_status = 1;
        s.last_at = 0;
        assert_eq!(mood(&s, 2, 60), Mood::Shocked);
        assert_eq!(mood(&s, 12, 60 * 60), Mood::Hyped);
    }
}
