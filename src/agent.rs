//! AI agents installed by `fili-ai` from GitHub releases, in `~/.local/opt/<name>-<tag>`. Claude Code updates itself
//! and is not listed.

use crate::report::{Action, Item, Source};
use crate::run;
use std::path::Path;
use std::process::Command;

const AGENTS: [(&str, &str); 2] = [("codex", "openai/codex"), ("opencode", "anomalyco/opencode")];

/// The tag of the installed release, from where the command in `~/.local/bin` points.
pub fn installed_tag(name: &str, target: &Path) -> Option<String> {
    let prefix = format!("{name}-");
    target.parent()?.ancestors().find_map(|d| d.file_name()?.to_str()?.strip_prefix(&prefix).map(str::to_owned))
}

fn latest_tag(repository: &str) -> Result<String, String> {
    let url = format!("https://github.com/{repository}/releases/latest");
    let end = run::output(Command::new("curl").args([
        "-fsSIL",
        "--max-time",
        "10",
        "-o",
        "/dev/null",
        "-w",
        "%{url_effective}",
        &url,
    ]))?;
    end.rsplit('/').next().map(str::to_owned).ok_or_else(|| format!("no release in {repository}"))
}

/// `None` when no such agent is installed. The latest tags are kept in `cache` for the checks without network.
pub fn check(home: &Path, cache: &Path, refresh: bool) -> Option<Source> {
    let mut source = Source::new("agents");
    let mut found = false;
    for (name, repository) in AGENTS {
        let Ok(target) = std::fs::read_link(home.join(".local/bin").join(name)) else { continue };
        let Some(current) = installed_tag(name, &target) else { continue };
        found = true;
        let file = cache.join(name);
        if refresh {
            match latest_tag(repository) {
                Ok(tag) => {
                    let _ = std::fs::create_dir_all(cache).and_then(|()| std::fs::write(&file, &tag));
                }
                Err(e) => source.error = Some(e),
            }
        }
        let Ok(new) = std::fs::read_to_string(&file) else { continue };
        if new.trim() != current {
            source.items.push(Item {
                name: name.to_owned(),
                current: Some(current),
                new: Some(new.trim().to_owned()),
                action: Some(Action::Update),
                homepage: Some(format!("https://github.com/{repository}/releases")),
                ..Default::default()
            });
        }
    }
    found.then_some(source)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    #[test]
    fn tag_from_the_link_of_the_command() {
        let target = Path::new("/h/.local/opt/codex-rust-v0.50.0/codex-x86_64-unknown-linux-musl");
        assert_eq!(super::installed_tag("codex", target).as_deref(), Some("rust-v0.50.0"));
        assert_eq!(super::installed_tag("opencode", Path::new("/usr/bin/opencode")), None);
    }
}
