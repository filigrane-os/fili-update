//! What the window shows, for whoever asks (`fili-context`, Mod+Y: "this update" means something to the assistant). The
//! file `$XDG_RUNTIME_DIR/fili/context/<pid>.json` is written, atomically, on each change and removed on exit
//! (docs/api.md of the distribution).

use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("fili/context").join(format!("{}.json", std::process::id())))
}

/// `state`: the pending updates by source, the selected one, whether an installation runs and what failed
pub fn publish(state: &str) {
    let (Some(p), Ok(Value::Object(mut s))) = (path(), serde_json::from_str::<Value>(state)) else { return };
    s.insert("app".into(), json!("Arrivage"));
    s.insert("pid".into(), json!(std::process::id()));
    s.insert(
        "about".into(),
        json!("Arrivage shows the pending updates of this machine, by source, and installs them all. `selected` is the line the user pointed at. Read with `fili-update check --json` and `fili-update status --json`. Never install (`fili-update apply`, the `update` action) without the user's explicit agreement."),
    );
    let text = Value::Object(s).to_string();
    if text.len() > 60_000 {
        return;
    }
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let tmp = p.with_extension("json.new");
    if fs::write(&tmp, text).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}

pub fn clear() {
    if let Some(p) = path() {
        let _ = fs::remove_file(p);
    }
}
