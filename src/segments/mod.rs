pub mod git;
pub mod stack;
pub mod system;

use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub struct Collected {
    pub git: Option<git::GitInfo>,
    pub stack: Vec<stack::Badge>,
}

/// Gather segments. The only slow probe (git status) runs on a detached thread
/// and gets `budget`; if it misses, we fall back to the last cached status and
/// kick off a background refresh. The prompt never waits longer than the budget.
pub fn collect(cwd: &Path, budget: Duration) -> Collected {
    let deadline = Instant::now() + budget;

    let git = git::find_repo(cwd).map(|repo| {
        let branch = git::read_head(&repo.gitdir);
        let (tx, rx) = mpsc::channel();
        let wd = repo.workdir.clone();
        std::thread::spawn(move || {
            let _ = tx.send(git::run_status(&wd));
        });
        (repo, branch, rx)
    });

    // Stack detection is pure file checks: do it while git runs.
    let stack = stack::detect(cwd);

    let git = git.map(|(repo, branch, rx)| {
        let wait = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(wait) {
            Ok(Some(st)) => {
                git::write_cache(&repo.workdir, &st);
                git::GitInfo { repo, branch, status: Some(st), stale: false }
            }
            Ok(None) => git::GitInfo { repo, branch, status: None, stale: false },
            Err(_) => {
                git::spawn_refresh(&repo.workdir);
                let st = git::read_cache(&repo.workdir);
                git::GitInfo { repo, branch, stale: st.is_some(), status: st }
            }
        }
    });

    Collected { git, stack }
}
