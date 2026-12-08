//! What `check` answers: one block per source, the same for the terminal, the window and the bar.

use serde::Serialize;

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Update,
    Install,
    Remove,
    /// Held back by the user (`xbps-pkgdb -m hold`): shown, never counted.
    Hold,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    pub name: String,
    pub current: Option<String>,
    pub new: Option<String>,
    pub action: Option<Action>,
    /// Bytes to download.
    pub download: Option<u64>,
    /// Change of disk usage in bytes.
    pub disk_delta: Option<i64>,
    pub homepage: Option<String>,
    pub reboot: bool,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Source {
    pub id: &'static str,
    pub items: Vec<Item>,
    /// Why the source cannot be applied as it is (local changes…).
    pub blocked: Option<String>,
    /// Why the source could not be read.
    pub error: Option<String>,
}

impl Source {
    pub fn new(id: &'static str) -> Self {
        Source { id, ..Default::default() }
    }

    pub fn pending(&self) -> usize {
        self.items.iter().filter(|i| i.action != Some(Action::Hold)).count()
    }
}

#[derive(Serialize, Debug)]
pub struct Report {
    pub count: usize,
    pub download: u64,
    pub disk_delta: i64,
    pub reboot: bool,
    pub sources: Vec<Source>,
}

impl Report {
    pub fn new(sources: Vec<Source>) -> Self {
        let live = || sources.iter().flat_map(|s| &s.items).filter(|i| i.action != Some(Action::Hold));
        Report {
            count: sources.iter().filter(|s| s.blocked.is_none()).map(Source::pending).sum(),
            download: live().filter_map(|i| i.download).sum(),
            disk_delta: live().filter_map(|i| i.disk_delta).sum(),
            reboot: live().any(|i| i.reboot),
            sources,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_cannot_be_applied_is_not_counted() {
        let mut distro = Source::new("distribution");
        distro.items = vec![Item { action: Some(Action::Update), ..Default::default() }];
        assert_eq!(Report::new(vec![distro.clone()]).count, 1);
        distro.blocked = Some("diverged".into());
        assert_eq!(Report::new(vec![distro]).count, 0);
    }
}
