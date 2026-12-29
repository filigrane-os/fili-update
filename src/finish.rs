//! What is left to do once the clone of Filigrane was pulled: nothing most of the time, else the smallest run of
//! `bootstrap.sh` that covers the files that changed.

use std::collections::BTreeSet;
use std::path::Path;

/// The parts of `bootstrap.sh` some changes call for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Shell,
    Dotfiles,
    Apps,
    All,
}

/// The options of `bootstrap.sh`, `None` when there is nothing to run. Two parts that share no option: all of it.
fn covering(parts: &BTreeSet<Part>) -> Option<&'static str> {
    match Vec::from_iter(parts)[..] {
        [] => None,
        [Part::Shell] => Some(" --fili-shell"),
        // Links the files of the fili-shell too
        [Part::Dotfiles] | [Part::Shell, Part::Dotfiles] => Some(" --dotfiles-only"),
        [Part::Apps] => Some(" --apps"),
        _ => Some(""),
    }
}

/// `edited`: the file existed before and still does, its link in the home folder is already right.
/// A path nobody thought of asks for everything: one run too many rather than a machine half updated.
fn part(path: &str, edited: bool, packaged: &dyn Fn(&str) -> bool) -> Option<Part> {
    // The hardware and personal layers have the same folders as the distribution
    let mut parts = path.splitn(3, '/');
    let path = match (parts.next(), parts.next(), parts.next()) {
        (Some("hardware" | "users"), Some(_), Some(rest)) => rest,
        _ => path,
    };
    let (top, rest) = path.split_once('/').unwrap_or(("", path));
    match top {
        // Read from the clone itself, or only used to develop and publish Filigrane
        "docs" | "tests" | "demo" | "distro" | "lib" | ".github" | ".claude" => None,
        "agents" => (!edited).then_some(Part::Dotfiles),
        "apps" => (!packaged(rest.split('/').next().unwrap_or(rest))).then_some(Part::Apps),
        "dotfiles" => {
            let script = rest.strip_prefix("home/.local/bin/");
            let shell = rest.starts_with("config/quickshell/")
                || rest.starts_with("config/fili-force-quit/")
                || script.is_some_and(|s| s.starts_with("bar-") || s.starts_with("fili-"));
            Some(if shell { Part::Shell } else { Part::Dotfiles })
        }
        "libs" | "themes" | "icons" => Some(Part::Dotfiles),
        "scripts" if rest.starts_with("icon-theme") => Some(Part::Dotfiles),
        "scripts" if !rest.starts_with("tty1-") => None,
        "" if Path::new(rest).extension().is_some_and(|e| e == "md") || matches!(rest, ".gitignore" | "install-void.sh") => None,
        _ => Some(Part::All),
    }
}

/// `changes`: `git diff --name-status --no-renames -z`, a status then a path, each ended by a zero byte.
/// `packaged`: whether a program of `apps/` is installed by a package, which is what brings its new versions.
pub fn options(changes: &str, packaged: &dyn Fn(&str) -> bool) -> Option<&'static str> {
    let mut parts = BTreeSet::new();
    let mut fields = changes.split('\0');
    while let (Some(status), Some(path)) = (fields.next(), fields.next()) {
        parts.extend(part(path, status == "M", packaged));
    }
    covering(&parts)
}

/// Packages install in `/usr/bin`, `bootstrap.sh` links what it builds in `~/.local/bin`.
pub fn packaged(name: &str) -> bool {
    Path::new("/usr/bin").join(name).exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(paths: &[&str]) -> Option<&'static str> {
        let changes: Vec<String> = paths.iter().map(|p| format!("M\0{p}\0")).collect();
        options(&changes.concat(), &|name| name == "fili-notes")
    }

    #[test]
    fn nothing_to_run() {
        assert_eq!(after(&[]), None);
        assert_eq!(after(&["apps/fili-notes/upstream"]), None);
        assert_eq!(after(&["README.md", "docs/bar.md", "tests/fili-shell/run.sh", "hardware/mac-t2/README.md"]), None);
        assert_eq!(after(&["agents/skills/filigrane/SKILL.md", "lib/i18n/fr.sh"]), None);
    }

    #[test]
    fn the_smallest_run_that_covers_the_changes() {
        assert_eq!(after(&["README.md", "dotfiles/config/quickshell/shell.qml"]), Some(" --fili-shell"));
        assert_eq!(after(&["dotfiles/home/.local/bin/bar-timer"]), Some(" --fili-shell"));
        assert_eq!(after(&["users/me/dotfiles/config/quickshell/bar/x.qml"]), Some(" --fili-shell"));
        assert_eq!(after(&["dotfiles/home/.local/bin/webapp-add"]), Some(" --dotfiles-only"));
        assert_eq!(after(&["dotfiles/config/niri/config.kdl", "dotfiles/config/quickshell/a.qml"]), Some(" --dotfiles-only"));
        assert_eq!(after(&["libs/fili-ui/upstream"]), Some(" --dotfiles-only"));
        assert_eq!(after(&["apps/fili-new/upstream"]), Some(" --apps"));
    }

    #[test]
    fn everything_when_in_doubt() {
        assert_eq!(after(&["packages/base.txt"]), Some(""));
        assert_eq!(after(&["hardware/mac-t2/setup.sh"]), Some(""));
        assert_eq!(after(&["bootstrap.sh"]), Some(""));
        assert_eq!(after(&["something/new"]), Some(""));
        assert_eq!(after(&["apps/fili-new/upstream", "dotfiles/config/quickshell/a.qml"]), Some(""));
    }

    #[test]
    fn a_new_skill_needs_its_link() {
        assert_eq!(options("A\0agents/skills/new/SKILL.md\0", &|_| true), Some(" --dotfiles-only"));
    }
}
