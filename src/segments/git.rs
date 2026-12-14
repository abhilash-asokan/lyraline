use crate::config::cache_dir;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub ahead: u32,
    pub behind: u32,
    pub staged: u32,
    pub unstaged: u32,
    pub untracked: u32,
    pub conflicts: u32,
}

impl Status {
    pub fn dirty(&self) -> bool {
        self.staged + self.unstaged + self.untracked + self.conflicts > 0
    }
}

#[derive(Clone, Debug)]
pub struct Repo {
    pub workdir: PathBuf,
    pub gitdir: PathBuf,
}

#[derive(Clone, Debug)]
pub struct GitInfo {
    pub repo: Repo,
    pub branch: String,
    pub status: Option<Status>,
    /// Status came from cache because the live probe blew the time budget.
    pub stale: bool,
}

/// Walk up from `cwd` looking for `.git` (a dir, or a file pointing at one for worktrees).
pub fn find_repo(cwd: &Path) -> Option<Repo> {
    let mut dir = Some(cwd);
    while let Some(d) = dir {
        let dot = d.join(".git");
        if dot.is_dir() {
            return Some(Repo { workdir: d.to_path_buf(), gitdir: dot });
        }
        if dot.is_file() {
            let s = std::fs::read_to_string(&dot).ok()?;
            let p = s.trim().strip_prefix("gitdir:")?.trim();
            let gd = if Path::new(p).is_absolute() { PathBuf::from(p) } else { d.join(p) };
            return Some(Repo { workdir: d.to_path_buf(), gitdir: gd });
        }
        dir = d.parent();
    }
    None
}

/// Branch straight from .git/HEAD: no subprocess, so it always beats the budget.
pub fn read_head(gitdir: &Path) -> String {
    match std::fs::read_to_string(gitdir.join("HEAD")) {
        Ok(s) => {
            let s = s.trim();
            if let Some(r) = s.strip_prefix("ref: ") {
                r.strip_prefix("refs/heads/").unwrap_or(r).to_string()
            } else {
                format!("@{}", &s[..s.len().min(7)])
            }
        }
        Err(_) => "?".into(),
    }
}

pub fn parse_porcelain(out: &str) -> Status {
    let mut st = Status::default();
    for line in out.lines() {
        if let Some(ab) = line.strip_prefix("# branch.ab ") {
            for part in ab.split_whitespace() {
                if let Some(n) = part.strip_prefix('+') {
                    st.ahead = n.parse().unwrap_or(0);
                } else if let Some(n) = part.strip_prefix('-') {
                    st.behind = n.parse().unwrap_or(0);
                }
            }
        } else if line.starts_with("1 ") || line.starts_with("2 ") {
            let xy = line.as_bytes().get(2..4).unwrap_or(b"..");
            if xy[0] != b'.' {
                st.staged += 1;
            }
            if xy[1] != b'.' {
                st.unstaged += 1;
            }
        } else if line.starts_with("u ") {
            st.conflicts += 1;
        } else if line.starts_with("? ") {
            st.untracked += 1;
        }
    }
    st
}

pub fn run_status(workdir: &Path) -> Option<Status> {
    let out = Command::new("git")
        .args(["--no-optional-locks", "status", "--porcelain=v2", "--branch"])
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(parse_porcelain(&String::from_utf8_lossy(&out.stdout)))
}

fn cache_file(workdir: &Path) -> PathBuf {
    // FNV-1a: stable, tiny, good enough to name a cache file.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in workdir.to_string_lossy().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    cache_dir().join("git").join(format!("{h:016x}.json"))
}

pub fn read_cache(workdir: &Path) -> Option<Status> {
    serde_json::from_slice(&std::fs::read(cache_file(workdir)).ok()?).ok()
}

pub fn write_cache(workdir: &Path, st: &Status) {
    let f = cache_file(workdir);
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(b) = serde_json::to_vec(st) {
        let tmp = f.with_extension(format!("{}", std::process::id()));
        if std::fs::write(&tmp, b).is_ok() {
            let _ = std::fs::rename(tmp, f);
        }
    }
}

/// Fire-and-forget: refresh the cache in a detached child so the next prompt is warm.
pub fn spawn_refresh(workdir: &Path) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = Command::new(exe)
            .arg("__git-refresh")
            .arg(workdir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

/// Commit counts for the last `days` days (index 0 = oldest, last = today).
pub fn commits_per_day(workdir: &Path, now: i64, days: usize) -> Option<Vec<u32>> {
    let out = Command::new("git")
        .args(["log", &format!("--since={}.days", days), "--format=%ct"])
        .current_dir(workdir)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let keys: Vec<String> = (0..days).rev().map(|d| crate::time::date_key_days_ago(now, d as i64)).collect();
    let mut counts = vec![0u32; days];
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Ok(t) = line.trim().parse::<i64>() {
            let k = crate::time::local(t).date_key();
            if let Some(i) = keys.iter().position(|x| *x == k) {
                counts[i] += 1;
            }
        }
    }
    Some(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_porcelain_v2() {
        let out = "# branch.oid abc\n# branch.head main\n# branch.ab +2 -1\n\
                   1 M. N... 100644 100644 100644 a b src/a.rs\n\
                   1 .M N... 100644 100644 100644 a b src/b.rs\n\
                   1 MM N... 100644 100644 100644 a b src/c.rs\n\
                   u UU N... 1 2 3 4 a b c d conflict.rs\n\
                   ? new.txt\n? other.txt\n";
        let st = parse_porcelain(out);
        assert_eq!(
            st,
            Status { ahead: 2, behind: 1, staged: 2, unstaged: 2, untracked: 2, conflicts: 1 }
        );
        assert!(st.dirty());
    }

    #[test]
    fn reads_detached_head() {
        let dir = std::env::temp_dir().join(format!("lyra-head-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("HEAD"), "ref: refs/heads/feature/x\n").unwrap();
        assert_eq!(read_head(&dir), "feature/x");
        std::fs::write(dir.join("HEAD"), "0123456789abcdef\n").unwrap();
        assert_eq!(read_head(&dir), "@0123456");
        let _ = std::fs::remove_dir_all(dir);
    }
}
