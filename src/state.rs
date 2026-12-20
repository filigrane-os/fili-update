//! What the last `apply` left, in `~/.local/state/filigrane/fili-update/last.json`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug, Default, Clone)]
pub struct Last {
    /// Seconds since 1970.
    pub when: u64,
    /// The boot during which the update was made: a restart is no longer needed after it.
    pub boot: String,
    /// Snapper snapshot of `/` taken before the update.
    pub snapshot: Option<u32>,
    pub reboot: bool,
    pub failed: Option<String>,
}

impl Last {
    pub fn now() -> Self {
        Last { when: epoch(), boot: boot_id(), ..Default::default() }
    }

    pub fn restart_pending(&self, boot: &str) -> bool {
        self.reboot && self.boot == boot
    }
}

pub fn epoch() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

pub fn boot_id() -> String {
    std::fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap_or_default().trim().to_owned()
}

/// `$XDG_STATE_HOME/filigrane`
pub fn directory() -> PathBuf {
    let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state");
    std::env::var_os("XDG_STATE_HOME").map_or_else(home, PathBuf::from).join("filigrane")
}

fn file() -> PathBuf {
    directory().join("fili-update/last.json")
}

pub fn read() -> Option<Last> {
    serde_json::from_str(&std::fs::read_to_string(file()).ok()?).ok()
}

pub fn write(last: &Last) {
    let file = file();
    let text = serde_json::to_string(last).expect("plain data");
    if let Err(e) = std::fs::create_dir_all(file.parent().expect("has a parent")).and_then(|()| std::fs::write(&file, text)) {
        eprintln!("fili-update: {}: {e}", file.display());
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn restart_is_forgotten_after_a_boot() {
        let last = super::Last { reboot: true, boot: "a".into(), ..Default::default() };
        assert!(last.restart_pending("a"));
        assert!(!last.restart_pending("b"));
    }
}
