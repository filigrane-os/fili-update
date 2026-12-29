//! The application behind a package: its display name and its icon, from the `.desktop` file of the same name.

use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub struct App {
    pub name: String,
    /// `None`: no icon of that name in the folders below
    pub icon: Option<PathBuf>,
}

/// Best first; the row draws it small.
const ICONS: [(&str, &str); 5] = [
    ("icons/hicolor/scalable/apps", "svg"),
    ("icons/hicolor/64x64/apps", "png"),
    ("icons/hicolor/48x48/apps", "png"),
    ("icons/hicolor/128x128/apps", "png"),
    ("pixmaps", "png"),
];

/// `share`: `/usr/share`. `None` for a package that is not an application (a library, the kernel…).
pub fn app(share: &Path, package: &str, language: &str) -> Option<App> {
    let text = std::fs::read_to_string(share.join("applications").join(format!("{package}.desktop"))).ok()?;
    let entry = text.split_once("[Desktop Entry]")?.1;
    // The next groups are its actions, which have a name of their own
    let entry = entry.split_once("\n[").map_or(entry, |(first, _)| first);
    let value = |key: &str| {
        entry.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim() == key).map(|(_, v)| v.trim().to_owned()))
    };
    if value("NoDisplay").as_deref() == Some("true") {
        return None;
    }
    let name = value(&format!("Name[{language}]")).or_else(|| value("Name"))?;
    let icon = value("Icon").and_then(|icon| {
        if icon.starts_with('/') {
            return Some(PathBuf::from(icon)).filter(|p| p.exists());
        }
        ICONS.iter().map(|(dir, kind)| share.join(dir).join(format!("{icon}.{kind}"))).find(|p| p.exists())
    });
    Some(App { name, icon })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_and_icon_of_an_application() {
        let share = std::env::temp_dir().join(format!("fili-update-desktop-{}", std::process::id()));
        let icons = share.join("icons/hicolor/48x48/apps");
        std::fs::create_dir_all(share.join("applications")).unwrap();
        std::fs::create_dir_all(&icons).unwrap();
        std::fs::write(icons.join("web.png"), "").unwrap();
        let write = |name: &str, text: &str| std::fs::write(share.join("applications").join(name), text).unwrap();
        write("web.desktop", "[Desktop Entry]\nName=Web\nName[fr]=Toile\nIcon=web\n[Desktop Action new]\nName=New\n");
        write("late.desktop", "[Desktop Entry]\nIcon=absent\n[Desktop Action new]\nName=New\n");
        write("hidden.desktop", "[Desktop Entry]\nName=Hidden\nNoDisplay=true\n");

        let web = |name: &str| Some(App { name: name.to_owned(), icon: Some(icons.join("web.png")) });
        assert_eq!(app(&share, "web", "fr"), web("Toile"));
        assert_eq!(app(&share, "web", "de"), web("Web"));
        assert_eq!(app(&share, "late", "fr"), None);
        assert_eq!(app(&share, "hidden", "fr"), None);
        assert_eq!(app(&share, "libfoo", "fr"), None);
        std::fs::remove_dir_all(&share).unwrap();
    }
}
