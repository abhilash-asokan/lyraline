//! The game layer on top of the XP system: achievements, daily quests and
//! Lyra's reactions to particular commands.

use crate::rpg::{Day, Kind, Moment, State};

/// Bonus XP for finishing the daily quest.
pub const QUEST_XP: u32 = 50;

pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
}

const fn a(id: &'static str, name: &'static str, desc: &'static str) -> Achievement {
    Achievement { id, name, desc }
}

pub const ACHIEVEMENTS: &[Achievement] = &[
    a("hello-world", "Hello, World", "Make your first commit"),
    a("first-push", "Ship It", "Push for the first time"),
    a("bug-slayer", "Bug Slayer", "Make a failing test run pass"),
    a("exterminator", "Exterminator", "Turn red tests green 10 times"),
    a("night-owl", "Night Owl", "Push between midnight and 4 am"),
    a("early-bird", "Early Bird", "Commit before 7 am"),
    a("weekend-warrior", "Weekend Warrior", "Commit on a weekend"),
    a("combo-25", "Godlike", "Reach a 25x combo"),
    a("clean-100", "Clean Hundred", "100 successful commands in a row"),
    a("marathon", "Marathon", "Finish a command that ran over 10 minutes"),
    a("living-dangerously", "Living Dangerously", "Force-push"),
    a("centurion", "Centurion", "Make 100 commits"),
    a("quest-7", "Questline", "Finish 7 daily quests"),
    a("streak-7", "On a Roll", "Code 7 days in a row"),
    a("streak-30", "Habit Forming", "Code 30 days in a row"),
    a("streak-100", "Unbreakable", "Code 100 days in a row"),
    a("level-5", "Apprentice", "Reach level 5"),
    a("level-10", "Adept", "Reach level 10"),
    a("level-25", "Archmage", "Reach level 25"),
];

pub fn achievement(id: &str) -> Option<&'static Achievement> {
    ACHIEVEMENTS.iter().find(|a| a.id == id)
}

fn is_force_push(cmd: &str) -> bool {
    let t: Vec<&str> = cmd.split_whitespace().collect();
    t.first() == Some(&"git")
        && t.get(1) == Some(&"push")
        && t.iter().any(|w| matches!(*w, "-f" | "--force" | "--force-with-lease") || w.starts_with("--force"))
}

/// Achievements this command earns that the state doesn't have yet.
pub fn newly_unlocked(s: &State, m: &Moment, kind: Kind, fixed: bool) -> Vec<&'static str> {
    let ok = m.status == 0;
    let weekend = m.wday == 0 || m.wday == 6;
    let checks: [(&str, bool); 19] = [
        ("hello-world", s.commits >= 1),
        ("first-push", s.pushes >= 1),
        ("bug-slayer", fixed),
        ("exterminator", s.fixes >= 10),
        ("night-owl", ok && kind == Kind::Push && m.hour < 4),
        ("early-bird", ok && kind == Kind::Commit && (4..7).contains(&m.hour)),
        ("weekend-warrior", ok && kind == Kind::Commit && weekend),
        ("combo-25", s.combo >= 25),
        ("clean-100", s.combo >= 100),
        ("marathon", ok && m.duration_ms >= 10 * 60 * 1000),
        ("living-dangerously", ok && is_force_push(m.cmd)),
        ("centurion", s.commits >= 100),
        ("quest-7", s.quests_done >= 7),
        ("streak-7", s.streak >= 7),
        ("streak-30", s.streak >= 30),
        ("streak-100", s.streak >= 100),
        ("level-5", s.level() >= 5),
        ("level-10", s.level() >= 10),
        ("level-25", s.level() >= 25),
    ];
    checks
        .iter()
        .filter(|(id, hit)| *hit && !s.achievements.contains_key(*id))
        .map(|(id, _)| *id)
        .collect()
}

// ── Daily quests ────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Commits,
    Pushes,
    Tests,
    Builds,
    Clean,
    Combo,
}

pub struct Quest {
    pub goal: Goal,
    pub target: u32,
}

impl Quest {
    pub fn progress(&self, d: &Day) -> u32 {
        match self.goal {
            Goal::Commits => d.commits,
            Goal::Pushes => d.pushes,
            Goal::Tests => d.tests,
            Goal::Builds => d.builds,
            Goal::Clean => d.clean,
            Goal::Combo => d.best_combo,
        }
    }

    pub fn text(&self) -> String {
        let n = self.target;
        match self.goal {
            Goal::Commits => format!("Make {n} commits"),
            Goal::Pushes => if n == 1 { "Push once".into() } else { format!("Push {n} times") },
            Goal::Tests => format!("Run the tests {n} times"),
            Goal::Builds => format!("Build {n} times"),
            Goal::Clean => format!("Run {n} commands without an error"),
            Goal::Combo => format!("Reach a {n}x combo"),
        }
    }
}

const QUESTS: &[(Goal, u32)] = &[
    (Goal::Commits, 3),
    (Goal::Commits, 5),
    (Goal::Pushes, 1),
    (Goal::Pushes, 2),
    (Goal::Tests, 3),
    (Goal::Builds, 3),
    (Goal::Clean, 40),
    (Goal::Clean, 75),
    (Goal::Combo, 15),
    (Goal::Combo, 25),
];

/// Today's quest: the same all day, different from day to day.
pub fn quest_for(date_key: &str) -> Quest {
    // FNV-1a over the date, so it's stable across runs and platforms.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in date_key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    let (goal, target) = QUESTS[(h % QUESTS.len() as u64) as usize];
    Quest { goal, target }
}

// ── Reactions ───────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    pub face: &'static str,
    pub line: &'static str,
}

fn r(face: &'static str, line: &'static str) -> Option<Reaction> {
    Some(Reaction { face, line })
}

/// Lyra's take on one specific command, when she has one.
pub fn react(cmd: &str, status: i32, duration_ms: u64, fixed_tests: bool) -> Option<Reaction> {
    let t: Vec<&str> = cmd.split_whitespace().collect();
    let first = t.first().copied().unwrap_or("");
    let has = |w: &str| t.iter().any(|x| *x == w);
    if fixed_tests {
        return r("(★ω★)", "YOU FIXED IT! green again");
    }
    if status == 127 {
        return r("(・・?)", "typo? never heard of that one");
    }
    if is_force_push(cmd) {
        return r("(⊙_⊙;)", "a force push?! bold move");
    }
    if first == "rm" && t.iter().any(|w| w.starts_with('-') && w.contains('r') && w.contains('f')) {
        return r("(¬_¬)", "careful with that rm -rf");
    }
    if status == 0 && duration_ms >= 5 * 60 * 1000 {
        return r("(－ω－)zZ", "…oh! it finished. I dozed off");
    }
    if first == "git" && t.get(1) == Some(&"commit") {
        let msg = cmd.to_lowercase();
        if ["\"wip\"", "'wip'", " wip", "\"fix\"", "'fix'", "\"asdf\"", "'.'", "\".\""].iter().any(|w| msg.ends_with(w)) {
            return r("(¬‿¬)", "that commit message, though…");
        }
    }
    if first == "sudo" && status == 0 {
        return r("(｀・ω・´)ゞ", "with great power…");
    }
    if (first == "vim" || first == "nvim") && has(":q!") {
        return r("(^_^;)", "escaped vim, nicely done");
    }
    if status == 0 && first == "git" && t.get(1) == Some(&"push") {
        return r("(ﾉ◕ヮ◕)ﾉ*:・ﾟ✧", "shipped!");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::State;

    fn moment<'a>(status: i32, cmd: &'a str, hour: u32, wday: u32) -> Moment<'a> {
        Moment { status, cmd, now: 1_000, today: "2026-12-14", hour, wday, duration_ms: 0 }
    }

    #[test]
    fn first_commit_unlocks_once() {
        let mut s = State::default();
        let o = s.record_moment(&moment(0, "git commit -m hi", 12, 2));
        assert!(o.unlocked.contains(&"hello-world"));
        let o = s.record_moment(&moment(0, "git commit -m again", 12, 2));
        assert!(!o.unlocked.contains(&"hello-world"));
    }

    #[test]
    fn red_to_green_tests() {
        let mut s = State::default();
        s.record_moment(&moment(1, "cargo test", 12, 2));
        let o = s.record_moment(&moment(0, "cargo test", 12, 2));
        assert!(o.unlocked.contains(&"bug-slayer"));
        assert_eq!(o.reaction.unwrap().face, "(★ω★)");
        assert_eq!(s.fixes, 1);
    }

    #[test]
    fn night_push_and_weekend_commit() {
        let mut s = State::default();
        assert!(s.record_moment(&moment(0, "git push", 2, 3)).unlocked.contains(&"night-owl"));
        assert!(s.record_moment(&moment(0, "git commit -m x", 14, 6)).unlocked.contains(&"weekend-warrior"));
    }

    #[test]
    fn quest_pays_once() {
        let q = quest_for("2026-12-14");
        let mut s = State::default();
        let cmd = match q.goal {
            Goal::Commits => "git commit -m x",
            Goal::Pushes => "git push",
            Goal::Tests => "cargo test",
            Goal::Builds => "cargo build",
            Goal::Clean | Goal::Combo => "ls",
        };
        let mut done = 0;
        for _ in 0..120 {
            if s.record_moment(&moment(0, cmd, 12, 2)).quest_done.is_some() {
                done += 1;
            }
        }
        assert_eq!(done, 1);
        assert_eq!(s.quests_done, 1);
        assert!(s.daily["2026-12-14"].quest_done);
    }

    #[test]
    fn quests_are_stable_and_vary() {
        assert_eq!(quest_for("2026-01-01").text(), quest_for("2026-01-01").text());
        let distinct: std::collections::HashSet<String> =
            (1..=28).map(|d| quest_for(&format!("2026-02-{d:02}")).text()).collect();
        assert!(distinct.len() >= 4);
    }

    #[test]
    fn reactions() {
        assert_eq!(react("git push --force", 0, 0, false).unwrap().face, "(⊙_⊙;)");
        assert_eq!(react("rm -rf build", 0, 0, false).unwrap().face, "(¬_¬)");
        assert_eq!(react("cargo build", 0, 6 * 60 * 1000, false).unwrap().face, "(－ω－)zZ");
        assert_eq!(react("gti status", 127, 0, false).unwrap().face, "(・・?)");
        assert_eq!(react("git commit -m 'wip'", 0, 0, false).unwrap().face, "(¬‿¬)");
        assert!(react("ls -la", 0, 0, false).is_none());
    }

    #[test]
    fn every_achievement_is_checked() {
        let s = State::default();
        let m = moment(0, "ls", 12, 2);
        // newly_unlocked's table must name every achievement exactly once.
        let ids: Vec<&str> = ACHIEVEMENTS.iter().map(|a| a.id).collect();
        for id in newly_unlocked(&s, &m, Kind::Other, false) {
            assert!(ids.contains(&id));
        }
        assert_eq!(ids.len(), 19);
    }
}
