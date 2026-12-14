//! The game layer on top of the XP system: achievements, daily quests and
//! Lyra's reactions to particular commands.

use crate::color::Rgb;
use crate::rpg::{Day, Kind, Moment, State};

/// Bonus XP for finishing the daily quest.
pub const QUEST_XP: u32 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Bronze, Tier::Silver, Tier::Gold];

    /// Distinct glyphs, so tiers still read without colour.
    pub fn glyph(self) -> &'static str {
        match self {
            Tier::Bronze => "●",
            Tier::Silver => "◆",
            Tier::Gold => "★",
        }
    }

    pub fn color(self) -> Rgb {
        match self {
            Tier::Bronze => Rgb(205, 127, 50),
            Tier::Silver => Rgb(200, 206, 220),
            Tier::Gold => Rgb(255, 211, 25),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Tier::Bronze => "bronze",
            Tier::Silver => "silver",
            Tier::Gold => "gold",
        }
    }
}

pub struct Achievement {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub tier: Tier,
    /// Hidden as ??? until unlocked.
    pub secret: bool,
}

const fn a(id: &'static str, name: &'static str, desc: &'static str, tier: Tier) -> Achievement {
    Achievement { id, name, desc, tier, secret: false }
}

const fn secret(id: &'static str, name: &'static str, desc: &'static str) -> Achievement {
    Achievement { id, name, desc, tier: Tier::Bronze, secret: true }
}

use Tier::{Bronze, Gold, Silver};

pub const ACHIEVEMENTS: &[Achievement] = &[
    a("hello-world", "Hello, World", "Make your first commit", Bronze),
    a("first-push", "Ship It", "Push for the first time", Bronze),
    a("bug-slayer", "Bug Slayer", "Make a failing test run pass", Bronze),
    a("exterminator", "Exterminator", "Turn red tests green 10 times", Silver),
    a("night-owl", "Night Owl", "Push between midnight and 4 am", Bronze),
    a("early-bird", "Early Bird", "Commit before 7 am", Bronze),
    a("weekend-warrior", "Weekend Warrior", "Commit on a weekend", Bronze),
    a("merge-day", "Merge Day", "Merge or rebase a branch", Bronze),
    a("combo-25", "Godlike", "Reach a 25x combo", Silver),
    a("combo-50", "Legendary", "Reach a 50x combo", Silver),
    a("clean-100", "Clean Hundred", "100 successful commands in a row", Gold),
    a("marathon", "Marathon", "Finish a command that ran over 10 minutes", Silver),
    a("living-dangerously", "Living Dangerously", "Force-push", Bronze),
    a("centurion", "Centurion", "Make 100 commits", Silver),
    a("commit-legend", "Commit Legend", "Make 1,000 commits", Gold),
    a("frequent-flyer", "Frequent Flyer", "Push 50 times", Silver),
    a("test-pilot", "Test Pilot", "Run your tests 100 times", Silver),
    a("apple-orchard", "Apple Orchard", "Build with Xcode or Swift", Bronze),
    a("cloud-deploy", "Cloud Deploy", "Deploy to a Salesforce org", Bronze),
    a("shipwright", "Shipwright", "Build a Docker image", Bronze),
    a("polyglot", "Polyglot", "Build or test in 3 different stacks", Silver),
    a("omniglot", "Omniglot", "Build or test in 5 different stacks", Gold),
    a("quest-7", "Questline", "Finish 7 daily quests", Silver),
    a("streak-7", "On a Roll", "Code 7 days in a row", Bronze),
    a("streak-30", "Habit Forming", "Code 30 days in a row", Silver),
    a("streak-100", "Unbreakable", "Code 100 days in a row", Gold),
    a("level-5", "Apprentice", "Reach level 5", Bronze),
    a("level-10", "Adept", "Reach level 10", Silver),
    a("level-25", "Archmage", "Reach level 25", Gold),
    secret("escape-artist", "Escape Artist", "Make it out of Vim"),
    secret("great-power", "With Great Power", "Run something with sudo"),
    secret("fearless", "Fearless", "rm -rf, and it worked"),
    secret("time-traveler", "Time Traveler", "git reflog or git reset --hard"),
    secret("friday-deploy", "Friday Deploy", "Push on a Friday after 4 pm"),
    secret("did-you-mean", "Did You Mean…", "Type a command that doesn't exist"),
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

/// Every achievement with whether this command (or the state) meets it.
fn table(s: &State, m: &Moment, kind: Kind, fixed: bool) -> Vec<(&'static str, bool)> {
    let ok = m.status == 0;
    let weekend = m.wday == 0 || m.wday == 6;
    let w: Vec<&str> = m.cmd.split_whitespace().collect();
    let first = w.first().copied().unwrap_or("");
    let git = |sub: &str| first == "git" && w.get(1) == Some(&sub);
    vec![
        ("hello-world", s.commits >= 1),
        ("first-push", s.pushes >= 1),
        ("bug-slayer", fixed),
        ("exterminator", s.fixes >= 10),
        ("night-owl", ok && kind == Kind::Push && m.hour < 4),
        ("early-bird", ok && kind == Kind::Commit && (4..7).contains(&m.hour)),
        ("weekend-warrior", ok && kind == Kind::Commit && weekend),
        ("merge-day", ok && (git("merge") || git("rebase")) && !w.contains(&"--abort")),
        ("combo-25", s.combo >= 25),
        ("combo-50", s.combo >= 50),
        ("clean-100", s.combo >= 100),
        ("marathon", ok && m.duration_ms >= 10 * 60 * 1000),
        ("living-dangerously", ok && is_force_push(m.cmd)),
        ("centurion", s.commits >= 100),
        ("commit-legend", s.commits >= 1000),
        ("frequent-flyer", s.pushes >= 50),
        ("test-pilot", s.tests >= 100),
        ("apple-orchard", ok && kind == Kind::Build && crate::rpg::stack_of(m.cmd) == Some("swift")),
        ("cloud-deploy", ok && kind == Kind::Build && crate::rpg::stack_of(m.cmd) == Some("salesforce")),
        ("shipwright", ok && kind == Kind::Build && crate::rpg::stack_of(m.cmd) == Some("docker")),
        ("polyglot", s.stacks.len() >= 3),
        ("omniglot", s.stacks.len() >= 5),
        ("quest-7", s.quests_done >= 7),
        ("streak-7", s.streak >= 7),
        ("streak-30", s.streak >= 30),
        ("streak-100", s.streak >= 100),
        ("level-5", s.level() >= 5),
        ("level-10", s.level() >= 10),
        ("level-25", s.level() >= 25),
        ("escape-artist", ok && matches!(first, "vim" | "nvim" | "vi")),
        ("great-power", ok && first == "sudo"),
        ("fearless", ok && first == "rm" && w.iter().any(|f| matches!(*f, "-rf" | "-fr" | "-Rf" | "-fR"))),
        ("time-traveler", ok && (git("reflog") || (git("reset") && w.contains(&"--hard")))),
        ("friday-deploy", ok && kind == Kind::Push && m.wday == 5 && m.hour >= 16),
        ("did-you-mean", m.status == 127),
    ]
}

/// Achievements this command earns that the state doesn't have yet.
pub fn newly_unlocked(s: &State, m: &Moment, kind: Kind, fixed: bool) -> Vec<&'static str> {
    table(s, m, kind, fixed)
        .into_iter()
        .filter(|(id, hit)| *hit && !s.achievements.contains_key(*id))
        .map(|(id, _)| id)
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
    fn every_achievement_is_checked_exactly_once() {
        let s = State::default();
        let m = moment(0, "ls", 12, 2);
        let mut checked: Vec<&str> = table(&s, &m, Kind::Other, false).iter().map(|(id, _)| *id).collect();
        let mut ids: Vec<&str> = ACHIEVEMENTS.iter().map(|a| a.id).collect();
        checked.sort_unstable();
        ids.sort_unstable();
        assert_eq!(checked, ids);
        assert_eq!(ids.len(), 35);
    }

    #[test]
    fn secret_achievements() {
        let s = State::default();
        let got = |cmd: &str, status: i32, hour: u32, wday: u32, kind: Kind| {
            newly_unlocked(&s, &moment(status, cmd, hour, wday), kind, false)
        };
        assert!(got("nvim src/main.rs", 0, 12, 2, Kind::Other).contains(&"escape-artist"));
        assert!(got("sudo make install", 0, 12, 2, Kind::Other).contains(&"great-power"));
        assert!(got("rm -rf target", 0, 12, 2, Kind::Other).contains(&"fearless"));
        assert!(!got("rm -r target", 0, 12, 2, Kind::Other).contains(&"fearless"));
        assert!(got("git reset --hard HEAD~1", 0, 12, 2, Kind::Other).contains(&"time-traveler"));
        assert!(got("git push", 0, 17, 5, Kind::Push).contains(&"friday-deploy"));
        assert!(!got("git push", 0, 15, 5, Kind::Push).contains(&"friday-deploy"));
        assert!(got("gti status", 127, 12, 2, Kind::Other).contains(&"did-you-mean"));
        assert!(got("git rebase main", 0, 12, 2, Kind::Other).contains(&"merge-day"));
        assert!(!got("git rebase --abort", 0, 12, 2, Kind::Other).contains(&"merge-day"));
    }

    #[test]
    fn stack_achievements() {
        let mut s = State::default();
        let o = s.record(0, "sf project deploy start -o dev", 1_000, "2026-12-14");
        assert!(o.unlocked.contains(&"cloud-deploy"));
        let o = s.record(0, "xcodebuild -scheme App", 1_000, "2026-12-14");
        assert!(o.unlocked.contains(&"apple-orchard"));
        assert!(!s.achievements.contains_key("polyglot"));
        assert!(s.record(0, "cargo build", 1_000, "2026-12-14").unlocked.contains(&"polyglot"));
        s.record(0, "./gradlew test", 1_000, "2026-12-14"); // ./gradlew is the jvm stack
        assert_eq!(s.stacks.iter().map(String::as_str).collect::<Vec<_>>(), ["jvm", "rust", "salesforce", "swift"]);
    }
}
