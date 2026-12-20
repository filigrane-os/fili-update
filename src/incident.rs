//! A failed update becomes an incident (`docs/api.md` of Filigrane): `fili-incident` notifies, nothing leaves the
//! machine by itself.

use crate::state;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::process::Command;

pub fn record(message: &str, log: &[String]) {
    let mut hasher = DefaultHasher::new();
    message.hash(&mut hasher);
    let signature = format!("{:016x}", hasher.finish());
    let when = state::epoch();
    let id = format!("fili-update-{when}-{}", &signature[..8]);
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    let incident = serde_json::json!({
        "id": id, "app": "fili-update", "repo": "filigrane-os/fili-update",
        "version": concat!("v", env!("CARGO_PKG_VERSION")), "kind": "manual", "signature": signature,
        "message": message, "when": when, "state": "new",
        "system": format!("Void Linux, kernel {}", kernel.trim()), "log": log,
    });
    let dir = state::directory().join("incidents");
    let file = dir.join(format!("{id}.json"));
    if std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(file, incident.to_string())).is_ok() {
        let _ = Command::new("fili-incident").args(["notify", &id]).spawn();
    }
}
