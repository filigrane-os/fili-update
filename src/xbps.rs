//! Void and Filigrane packages: the dry run of `xbps-install`, completed with the package database.

use crate::report::{Action, Item, Source};
use crate::run;
use std::collections::HashMap;
use std::process::Command;

const PKGDB: &str = "/var/db/xbps/pkgdb-0.38.plist";

#[derive(Debug, Default, PartialEq)]
pub struct Installed {
    pub version: String,
    pub size: u64,
    pub homepage: Option<String>,
}

/// The few fields needed from the package database, a property list written by xbps with one tag per line and tabs
/// for the depth: a package at one tab, its fields at two.
pub fn parse_pkgdb(text: &str) -> HashMap<String, Installed> {
    let mut all: HashMap<String, Installed> = HashMap::new();
    let (mut package, mut field) = (None, "");
    for line in text.lines() {
        let tag = line.trim_start_matches('\t');
        match line.len() - tag.len() {
            1 => {
                if let Some(name) = value(tag, "key") {
                    package = Some(name);
                }
            }
            2 => {
                let Some(name) = package else { continue };
                if let Some(key) = value(tag, "key") {
                    field = key;
                    continue;
                }
                let entry = all.entry(name.to_owned()).or_default();
                match field {
                    "pkgver" => {
                        if let Some((_, v)) = value(tag, "string").and_then(split_pkgver) {
                            v.clone_into(&mut entry.version);
                        }
                    }
                    "installed_size" => entry.size = value(tag, "integer").and_then(|n| n.parse().ok()).unwrap_or(0),
                    "homepage" => entry.homepage = value(tag, "string").map(str::to_owned),
                    _ => {}
                }
                field = "";
            }
            _ => {}
        }
    }
    all
}

fn value<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    line.strip_prefix('<')?.strip_prefix(tag)?.strip_prefix('>')?.strip_suffix('>')?.strip_suffix(tag)?.strip_suffix("</")
}

/// `fili-mail-1.21.0_27` -> (`fili-mail`, `1.21.0_27`)
pub fn split_pkgver(pkgver: &str) -> Option<(&str, &str)> {
    pkgver.rsplit_once('-')
}

/// Packages whose new version only runs after a restart of the machine or of the session.
pub fn needs_reboot(name: &str) -> bool {
    let kernel = name
        .strip_prefix("linux")
        .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()) && v.chars().all(|c| c.is_ascii_digit() || c == '.'));
    kernel || matches!(name, "linux-t2" | "glibc" | "niri" | "fili-niri")
}

/// One line per package: `pkgver action arch repository installed-size download-size`.
pub fn parse_dry_run(text: &str, installed: &HashMap<String, Installed>) -> Vec<Item> {
    text.lines().filter_map(|line| item(line, installed)).collect()
}

fn item(line: &str, installed: &HashMap<String, Installed>) -> Option<Item> {
    let mut words = line.split_whitespace();
    let (name, version) = split_pkgver(words.next()?)?;
    let action = match words.next()? {
        "update" | "downgrade" | "reinstall" => Action::Update,
        "install" => Action::Install,
        "remove" => Action::Remove,
        "hold" => Action::Hold,
        _ => return None, // "configure": nothing new to bring in
    };
    let mut sizes = words.skip(2).map(|w| w.parse::<u64>().ok());
    let (size, download) = (sizes.next().flatten(), sizes.next().flatten());
    let old = installed.get(name);
    let old_size = i64::try_from(old.map_or(0, |o| o.size)).unwrap_or(i64::MAX);
    let remove = action == Action::Remove;
    // The version and home page are copied out of the package database, which is only borrowed
    Some(Item {
        name: name.to_owned(),
        current: old.map(|o| o.version.clone()),
        new: (!remove).then(|| version.to_owned()),
        action: Some(action),
        download: download.filter(|_| !remove),
        disk_delta: if remove {
            Some(-old_size)
        } else {
            size.map(|s| i64::try_from(s).unwrap_or(i64::MAX).saturating_sub(old_size))
        },
        homepage: (!remove).then(|| release_notes(name, version)).flatten().or_else(|| old.and_then(|o| o.homepage.clone())),
        reboot: needs_reboot(name),
    })
}

/// The release of a Filigrane application, whose package only names the distribution as its home page.
fn release_notes(name: &str, version: &str) -> Option<String> {
    // Packages of the distribution's repository that have no repository of their own
    if !name.starts_with("fili-") || matches!(name, "fili-repo" | "fili-niri" | "fili-apps" | "fili-icons") {
        return None;
    }
    let tag = version.rsplit_once('_').map_or(version, |(v, _)| v);
    Some(format!("https://github.com/filigrane-os/{name}/releases/tag/v{tag}"))
}

/// With `refresh`, `-M` reads the remote indexes into memory: no root, nothing written.
pub fn check(refresh: bool) -> Source {
    let mut source = Source::new("packages");
    let installed = std::fs::read_to_string(PKGDB).map(|t| parse_pkgdb(&t)).unwrap_or_default();
    match run::output(Command::new("xbps-install").arg(if refresh { "-Mun" } else { "-un" })) {
        Ok(text) => source.items = parse_dry_run(&text, &installed),
        Err(e) => source.error = Some(e),
    }
    source
}

#[cfg(test)]
mod tests {
    use super::*;

    const DB: &str = "<plist version=\"1.0\">\n<dict>\n\t<key>fili-preview</key>\n\t<dict>\n\t\t<key>homepage</key>\n\t\t<string>https://example.org</string>\n\t\t<key>installed_size</key>\n\t\t<integer>1000</integer>\n\t\t<key>pkgver</key>\n\t\t<string>fili-preview-1.9.0_13</string>\n\t\t<key>run_depends</key>\n\t\t<array>\n\t\t\t<string>glibc&gt;=2.39_1</string>\n\t\t</array>\n\t</dict>\n</dict>\n</plist>\n";

    #[test]
    fn reads_the_package_database() {
        let db = parse_pkgdb(DB);
        let expected = Installed { version: "1.9.0_13".into(), size: 1000, homepage: Some("https://example.org".into()) };
        assert_eq!(db.get("fili-preview"), Some(&expected));
        assert_eq!(db.len(), 1);
    }

    #[test]
    fn completes_an_update_with_what_is_installed() {
        let line = "fili-preview-1.9.1_14 update x86_64 https://example.org/repo 1500 700\n";
        let items = parse_dry_run(line, &parse_pkgdb(DB));
        assert_eq!(items[0].current.as_deref(), Some("1.9.0_13"));
        assert_eq!(items[0].new.as_deref(), Some("1.9.1_14"));
        assert_eq!((items[0].download, items[0].disk_delta), (Some(700), Some(500)));
    }

    #[test]
    fn filigrane_applications_link_to_their_release() {
        assert_eq!(
            release_notes("fili-mail", "1.21.0_3").as_deref(),
            Some("https://github.com/filigrane-os/fili-mail/releases/tag/v1.21.0")
        );
        assert_eq!(release_notes("fili-repo", "1_1"), None);
        assert_eq!(release_notes("glibc", "2.39_1"), None);
    }

    #[test]
    fn new_dependency_removal_hold_and_configure() {
        let text = "libfoo-1_1 install x86_64 r 300 100\nfili-preview-1.9.0_13 remove x86_64 r 1000 0\n\
                    bar-2_1 hold x86_64 r 10 5\nbaz-1_1 configure x86_64 r 1 1\n";
        let items = parse_dry_run(text, &parse_pkgdb(DB));
        let actions: Vec<_> = items.iter().map(|i| i.action.unwrap()).collect();
        assert_eq!(actions, [Action::Install, Action::Remove, Action::Hold]);
        assert_eq!(items[0].disk_delta, Some(300));
        assert_eq!((items[1].disk_delta, items[1].new.as_deref()), (Some(-1000), None));
    }

    #[test]
    fn reboot_is_for_kernel_libc_and_compositor() {
        for name in ["linux6.18", "glibc", "fili-niri"] {
            assert!(needs_reboot(name), "{name}");
        }
        for name in ["linux", "linux6.18-headers", "linux-firmware-intel", "glib"] {
            assert!(!needs_reboot(name), "{name}");
        }
    }
}
