//! The distribution itself, a git clone: one item per commit not yet pulled.

use crate::report::{Action, Item, Source};
use crate::run;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    run::output(Command::new("git").arg("-C").arg(dir).args(args).env("GIT_TERMINAL_PROMPT", "0"))
}

pub fn check(dir: &Path, refresh: bool) -> Source {
    let mut source = Source::new("distribution");
    if let Err(e) = read(dir, refresh, &mut source) {
        source.error = Some(e);
    }
    source
}

fn read(dir: &Path, refresh: bool, source: &mut Source) -> Result<(), String> {
    if refresh {
        git(dir, &["fetch", "--quiet"])?;
    }
    let counts = git(dir, &["rev-list", "--left-right", "--count", "HEAD...@{upstream}"])?;
    let mut counts = counts.split_whitespace().map(|n| n.parse::<u32>().unwrap_or(0));
    let (ahead, behind) = (counts.next().unwrap_or(0), counts.next().unwrap_or(0));
    if behind == 0 {
        return Ok(());
    }
    // One line per commit, newest first: short hash, then subject
    let log = git(dir, &["log", "--format=%h %s", "HEAD..@{upstream}"])?;
    source.items = log
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(hash, subject)| Item {
            name: subject.to_owned(),
            new: Some(hash.to_owned()),
            action: Some(Action::Update),
            ..Default::default()
        })
        .collect();
    source.blocked = if ahead > 0 {
        Some(format!("{ahead} local commit(s): the clone has diverged"))
    } else if !git(dir, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        Some("local changes in the clone".to_owned())
    } else {
        None
    };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(dir: &Path, subject: &str) {
        std::fs::write(dir.join("file"), subject).unwrap();
        git(dir, &["add", "file"]).unwrap();
        let who = ["-c", "user.name=test", "-c", "user.email=test@example.org", "-c", "commit.gpgsign=false"];
        git(dir, &[&who[..], &["commit", "--quiet", "-m", subject]].concat()).unwrap();
    }

    #[test]
    fn behind_then_local_changes_then_diverged() {
        let root = std::env::temp_dir().join(format!("fili-update-distro-{}", std::process::id()));
        let (origin, clone) = (root.join("origin"), root.join("clone"));
        std::fs::create_dir_all(&origin).unwrap();
        git(&origin, &["init", "--quiet"]).unwrap();
        commit(&origin, "first");
        git(&root, &["clone", "--quiet", "origin", "clone"]).unwrap();
        assert!(check(&clone, true).items.is_empty());

        commit(&origin, "second");
        let source = check(&clone, true);
        assert_eq!(source.items[0].name, "second");
        assert_eq!(source.blocked, None);

        std::fs::write(clone.join("file"), "edited").unwrap();
        assert_eq!(check(&clone, false).blocked.as_deref(), Some("local changes in the clone"));

        commit(&clone, "mine");
        assert!(check(&clone, false).blocked.unwrap().contains("diverged"));
        std::fs::remove_dir_all(&root).unwrap();
    }
}
