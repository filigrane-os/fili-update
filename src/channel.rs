//! Update channels (docs/channels.md): which branch of the distribution's git clone and which xbps repository of
//! Filigrane the machine follows. `stable` is the default and needs nothing; `test` and `dev` add a file of
//! `/etc/xbps.d` (written by the root helper) whose repository comes before the stable one.

use crate::run;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const NAMES: [&str; 3] = ["stable", "test", "dev"];

/// The branch of the distribution's git repository that goes with a channel.
pub fn branch(channel: &str) -> &'static str {
    match channel {
        "test" => "test",
        "dev" => "develop",
        _ => "main",
    }
}

/// The file the helper writes for `test` and `dev`; absent on `stable`.
pub fn xbps_file() -> PathBuf {
    std::env::var_os("FILI_UPDATE_CHANNEL_FILE").map_or_else(|| "/etc/xbps.d/05-fili-channel.conf".into(), PathBuf::from)
}

/// The channel named by the first line of the helper's file (`# fili-update channel: test`).
pub fn parse(text: &str) -> &str {
    let name = text.lines().find_map(|l| l.strip_prefix("# fili-update channel:")).map(str::trim);
    name.and_then(|n| NAMES.iter().find(|c| **c == n)).copied().unwrap_or("stable")
}

/// The channel of the packages: what the helper last wrote.
pub fn packages() -> String {
    std::fs::read_to_string(xbps_file()).map_or_else(|_| "stable".to_owned(), |t| parse(&t).to_owned())
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    run::output(Command::new("git").arg("-C").arg(dir).args(args).env("GIT_TERMINAL_PROMPT", "0")).map(|s| s.trim().to_owned())
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Status {
    /// The channel of the packages
    pub channel: String,
    /// The branch the clone of the distribution is on, `None` without a clone
    pub branch: Option<String>,
    /// The branch that goes with the channel
    pub expected: &'static str,
    /// Why the clone does not follow the channel, `None` when it does (or when there is no clone)
    pub mismatch: Option<String>,
}

pub fn status(clone: Option<&Path>) -> Status {
    let channel = packages();
    let expected = branch(&channel);
    let branch = clone.and_then(|dir| git(dir, &["rev-parse", "--abbrev-ref", "HEAD"]).ok());
    let mismatch = branch.as_deref().filter(|b| *b != expected).map(|b| {
        crate::i18n::tr("The copy of Filigrane is on the branch %1, the %2 channel follows %3.")
            .replace("%1", b)
            .replace("%2", &channel)
            .replace("%3", expected)
    });
    Status { channel, branch, expected, mismatch }
}

/// What has to happen to the clone for a channel, checked before anything is changed.
#[derive(Debug, PartialEq)]
pub enum Clone {
    /// No clone, or already on the right branch
    Nothing,
    Switch,
    /// The branch is not published (yet): the clone stays where it is
    Missing,
}

/// Branches a channel may leave: a clone on any other branch (work in progress) is never moved.
fn channel_branch(name: &str) -> bool {
    NAMES.iter().any(|c| branch(c) == name)
}

pub fn plan_clone(dir: &Path, channel: &str) -> Result<Clone, String> {
    let current = git(dir, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    let target = branch(channel);
    if current == target {
        return Ok(Clone::Nothing);
    }
    if !channel_branch(&current) {
        return Err(format!("the clone of Filigrane is on the branch {current}: switch it by hand"));
    }
    if !git(dir, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
        return Err("the clone of Filigrane has local changes: nothing was changed".to_owned());
    }
    git(dir, &["fetch", "--quiet", "origin"])?;
    let remote = format!("refs/remotes/origin/{target}");
    Ok(if git(dir, &["rev-parse", "--verify", "--quiet", &remote]).is_ok() { Clone::Switch } else { Clone::Missing })
}

/// `git switch` creates the local branch tracking `origin/<branch>` when it is not there yet.
pub fn switch_clone(dir: &Path, channel: &str) -> Result<(), String> {
    git(dir, &["switch", "--quiet", branch(channel)]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_from_the_helper_file() {
        assert_eq!(parse("# fili-update channel: test\nrepository=https://x/repo-test\n"), "test");
        assert_eq!(parse("# fili-update channel: dev\n"), "dev");
        assert_eq!(parse("# fili-update channel: nightly\n"), "stable", "an unknown name is not a channel");
        assert_eq!(parse(""), "stable");
    }

    #[test]
    fn branches_of_the_channels() {
        assert_eq!(branch("stable"), "main");
        assert_eq!(branch("test"), "test");
        assert_eq!(branch("dev"), "develop");
        assert!(channel_branch("develop") && !channel_branch("feat/x"));
    }

    fn commit(dir: &Path, subject: &str) {
        std::fs::write(dir.join("file"), subject).unwrap();
        git(dir, &["add", "file"]).unwrap();
        let who = ["-c", "user.name=test", "-c", "user.email=test@example.org", "-c", "commit.gpgsign=false"];
        git(dir, &[&who[..], &["commit", "--quiet", "-m", subject]].concat()).unwrap();
    }

    #[test]
    fn the_clone_follows_the_channel_only_when_it_can() {
        let root = std::env::temp_dir().join(format!("fili-update-channel-{}", std::process::id()));
        let (origin, clone) = (root.join("origin"), root.join("clone"));
        std::fs::create_dir_all(&origin).unwrap();
        git(&origin, &["init", "--quiet", "-b", "main"]).unwrap();
        commit(&origin, "first");
        git(&origin, &["branch", "develop"]).unwrap();
        git(&root, &["clone", "--quiet", "origin", "clone"]).unwrap();

        assert_eq!(plan_clone(&clone, "stable"), Ok(Clone::Nothing));
        assert_eq!(plan_clone(&clone, "test"), Ok(Clone::Missing), "no test branch published");
        assert_eq!(plan_clone(&clone, "dev"), Ok(Clone::Switch));
        switch_clone(&clone, "dev").unwrap();
        assert_eq!(git(&clone, &["rev-parse", "--abbrev-ref", "@{upstream}"]).unwrap(), "origin/develop");

        std::fs::write(clone.join("file"), "edited").unwrap();
        assert!(plan_clone(&clone, "stable").unwrap_err().contains("local changes"));
        git(&clone, &["checkout", "--quiet", "file"]).unwrap();

        git(&clone, &["switch", "--quiet", "-c", "feat/x"]).unwrap();
        assert!(plan_clone(&clone, "stable").unwrap_err().contains("feat/x"), "work in progress is never moved");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
