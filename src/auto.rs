//! Automatic updates (docs/automatic-updates.md): off until the user turns them on, which an administrator confirms
//! once (`fili-update-helper auto-consent on`). Then `fili-update auto tick`, started when the session goes idle
//! (swayidle) and every hour by the bar, installs the package updates when they are due, on mains power, and says
//! what it did in a notification. It never restarts the computer.

use crate::report::Report;
use crate::{apply, state};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const DAY: u64 = 86_400;
/// The hourly tick must not push a daily update a little later every day
const SLACK: u64 = 4 * 3600;
/// After a failure, the next try waits this long rather than a whole period
const RETRY: u64 = 6 * 3600;

// Independent switches of the settings file, read and written as they are
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// The user's side of the switch: off wins over the consent of the administrator
    pub enabled: bool,
    /// Seconds between two updates
    pub every: u64,
    /// Only when the session is idle (the tick of swayidle)
    pub idle: bool,
    pub on_battery: bool,
    pub notify: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { enabled: true, every: DAY, idle: true, on_battery: false, notify: true }
    }
}

/// The `[auto]` table of fili-update.toml: `enabled`, `frequency` ("daily", "weekly"), `idle`, `on_battery`, `notify`.
pub fn parse(text: &str) -> Settings {
    let mut s = Settings::default();
    for (key, value) in table(text, "auto") {
        let flag = match value.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        match (key.as_str(), flag) {
            ("enabled", Some(b)) => s.enabled = b,
            ("idle", Some(b)) => s.idle = b,
            ("on_battery", Some(b)) => s.on_battery = b,
            ("notify", Some(b)) => s.notify = b,
            ("frequency", None) => {
                s.every = match value.trim_matches('"') {
                    "weekly" => 7 * DAY,
                    "daily" => DAY,
                    _ => s.every,
                }
            }
            _ => {}
        }
    }
    s
}

pub fn frequency(s: &Settings) -> &'static str {
    if s.every >= 7 * DAY { "weekly" } else { "daily" }
}

/// `key = value` lines of one table, comments left out
fn table(text: &str, name: &str) -> Vec<(String, String)> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split_once('#').map_or(line, |(l, _)| l).trim();
        if line.starts_with('[') {
            inside = line == format!("[{name}]");
        } else if inside && let Some((k, v)) = line.split_once('=') {
            out.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    out
}

/// `text` with `key = value` in `[table]`: the line replaced when it is there, otherwise added (with the table).
pub fn set_key(text: &str, name: &str, key: &str, value: &str) -> String {
    let header = format!("[{name}]");
    let mut out: Vec<String> = Vec::new();
    let (mut inside, mut found, mut done) = (false, false, false);
    for line in text.lines() {
        let bare = line.trim();
        if bare.starts_with('[') {
            if inside && !done {
                // Before the next table, after the last line of this one
                let at = out.iter().rposition(|l| !l.trim().is_empty()).map_or(out.len(), |i| i + 1);
                out.insert(at, format!("{key} = {value}"));
                done = true;
            }
            inside = bare == header;
            found |= inside;
        } else if inside && !done && bare.split_once('=').is_some_and(|(k, _)| k.trim() == key) {
            out.push(format!("{key} = {value}"));
            done = true;
            continue;
        }
        out.push(line.to_owned());
    }
    if !found {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push(header);
    }
    if !done {
        out.push(format!("{key} = {value}"));
    }
    out.join("\n") + "\n"
}

pub fn settings_file() -> PathBuf {
    crate::theme::path()
}

pub fn settings() -> Settings {
    parse(&std::fs::read_to_string(settings_file()).unwrap_or_default())
}

pub fn write_setting(key: &str, value: &str) -> Result<(), String> {
    let file = settings_file();
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let new = set_key(&text, "auto", key, value);
    std::fs::create_dir_all(file.parent().expect("has a parent"))
        .and_then(|()| std::fs::write(&file, new))
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The list of the users who turned automatic updates on, written by the helper as root (`uid login` per line).
pub fn consent_file() -> PathBuf {
    std::env::var_os("FILI_UPDATE_CONSENT").map_or_else(|| "/var/lib/fili-update/auto-consent".into(), PathBuf::from)
}

pub fn consented_in(text: &str, uid: u32) -> bool {
    text.lines().any(|l| l.split_whitespace().next() == Some(&uid.to_string()))
}

pub fn consented() -> bool {
    std::fs::read_to_string(consent_file()).is_ok_and(|t| consented_in(&t, crate::sys::uid()))
}

/// On mains power, or a machine without a battery of its own (the batteries of a mouse or headphones have
/// `scope = Device`).
pub fn on_mains(dir: &Path) -> bool {
    let read = |p: PathBuf| std::fs::read_to_string(p).map(|s| s.trim().to_owned()).unwrap_or_default();
    let mut battery = false;
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        match read(p.join("type")).as_str() {
            "Mains" if read(p.join("online")) == "1" => return true,
            "Battery" if read(p.join("scope")) != "Device" => battery = true,
            _ => {}
        }
    }
    !battery
}

fn power_dir() -> PathBuf {
    std::env::var_os("FILI_UPDATE_POWER").map_or_else(|| "/sys/class/power_supply".into(), PathBuf::from)
}

/// What the automatic updates did, in `~/.local/state/filigrane/fili-update/auto.json`.
#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq)]
pub struct Last {
    /// Seconds since 1970 of the last try, done or not
    pub tried: u64,
    pub ok: bool,
    /// Packages installed by it
    pub updated: Vec<String>,
    pub reboot: bool,
    pub failed: Option<String>,
}

fn last_file() -> PathBuf {
    state::directory().join("fili-update/auto.json")
}

pub fn last() -> Option<Last> {
    serde_json::from_str(&std::fs::read_to_string(last_file()).ok()?).ok()
}

fn write_last(last: &Last) {
    let file = last_file();
    let text = serde_json::to_string(last).expect("plain data");
    if let Err(e) = std::fs::create_dir_all(file.parent().expect("has a parent")).and_then(|()| std::fs::write(&file, text)) {
        eprintln!("fili-update: {}: {e}", file.display());
    }
}

pub fn due(last: Option<&Last>, every: u64, now: u64) -> bool {
    match last {
        None => true,
        Some(l) => {
            let wait = if l.ok { every.saturating_sub(SLACK) } else { RETRY.min(every) };
            now.saturating_sub(l.tried) >= wait
        }
    }
}

/// Why a tick did nothing, or what it did.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Off,
    NoConsent,
    NotDue,
    OnBattery,
    NotIdle,
    Busy,
    Nothing,
    WouldInstall(usize),
    Installed(usize),
    Failed(String),
}

impl Outcome {
    pub fn text(&self) -> String {
        match self {
            Outcome::Off => "automatic updates are off".into(),
            Outcome::NoConsent => "automatic updates are not confirmed by an administrator (fili-update auto on)".into(),
            Outcome::NotDue => "not due yet".into(),
            Outcome::OnBattery => "on battery: waiting for mains power".into(),
            Outcome::NotIdle => "waiting for the session to be idle".into(),
            Outcome::Busy => "another automatic update is running".into(),
            Outcome::Nothing => "nothing to install".into(),
            Outcome::WouldInstall(n) => format!("would install {n} package update(s) now (dry run)"),
            Outcome::Installed(n) => format!("{n} package update(s) installed"),
            Outcome::Failed(why) => format!("failed: {why}"),
        }
    }
}

pub struct Conditions {
    pub settings: Settings,
    pub consented: bool,
    pub last: Option<Last>,
    pub now: u64,
    pub mains: bool,
    pub idle: bool,
}

/// Whether to go on: `None` when every condition holds.
pub fn blocked(c: &Conditions) -> Option<Outcome> {
    if !c.settings.enabled {
        Some(Outcome::Off)
    } else if !c.consented {
        Some(Outcome::NoConsent)
    } else if !due(c.last.as_ref(), c.settings.every, c.now) {
        Some(Outcome::NotDue)
    } else if !c.mains && !c.settings.on_battery {
        Some(Outcome::OnBattery)
    } else if c.settings.idle && !c.idle {
        Some(Outcome::NotIdle)
    } else {
        None
    }
}

/// One automatic update for the whole session: the idle tick and the hourly one can meet. Released on exit.
fn lock() -> Option<std::fs::File> {
    let file = state::directory().join("fili-update/auto.lock");
    std::fs::create_dir_all(file.parent()?).ok()?;
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(file).ok()?;
    // flock(LOCK_EX | LOCK_NB), held as long as the file is open
    f.try_lock().is_ok().then_some(f)
}

/// Only the packages: the restricted ones are built, the distribution needs `bootstrap.sh`, the agents are fetched
/// by their own program; they stay for the window.
pub fn packages_only(report: Report) -> Report {
    Report::new(report.sources.into_iter().filter(|s| s.id == "packages").collect())
}

pub fn tick(idle: bool, dry_run: bool, check: impl FnOnce() -> Report) -> Outcome {
    let conditions = Conditions {
        settings: settings(),
        consented: consented(),
        last: last(),
        now: state::epoch(),
        mains: on_mains(&power_dir()),
        idle,
    };
    if let Some(why) = blocked(&conditions) {
        return why;
    }
    let Some(_lock) = lock() else { return Outcome::Busy };
    let report = packages_only(check());
    if let Some(why) = report.sources.first().and_then(|s| s.error.clone()) {
        if !dry_run {
            // Recorded and returned: two owners
            write_last(&Last { tried: state::epoch(), failed: Some(why.clone()), ..Default::default() });
        }
        return Outcome::Failed(why);
    }
    if report.count == 0 {
        if !dry_run {
            write_last(&Last { tried: state::epoch(), ok: true, ..Default::default() });
        }
        return Outcome::Nothing;
    }
    if dry_run {
        return Outcome::WouldInstall(report.count);
    }
    let names: Vec<String> =
        report.sources.iter().flat_map(|s| &s.items).filter(|i| i.action.is_some()).map(|i| i.name.clone()).collect();
    let context = apply::Context { restricted_tool: PathBuf::new(), clone: None, progress: false, automatic: true };
    let start = state::epoch();
    let ok = apply::apply(&report, &context);
    // What `apply` wrote for this run; nothing when it stopped before (no space, authorisation refused by polkit)
    let failed = (!ok).then(|| {
        let this = state::read().filter(|l| l.when >= start).and_then(|l| l.failed);
        this.unwrap_or_else(|| "not installed (free space or authorisation)".into())
    });
    let last =
        Last { tried: state::epoch(), ok, updated: if ok { names } else { Vec::new() }, reboot: ok && report.reboot, failed };
    write_last(&last);
    if conditions.settings.notify {
        notify(&last);
    }
    match last.failed {
        Some(why) => Outcome::Failed(why),
        None => Outcome::Installed(last.updated.len()),
    }
}

/// The text of the notification: a title, then the packages (the first few) and what is left to do.
pub fn message(last: &Last) -> (String, String) {
    if let Some(why) = &last.failed {
        return (
            crate::i18n::tr("Automatic update failed").to_owned(),
            format!("{why}. {}", crate::i18n::tr("Open Arrivage to try again.")),
        );
    }
    let n = last.updated.len();
    let title = if n == 1 {
        crate::i18n::tr("1 update installed").to_owned()
    } else {
        crate::i18n::tr("%1 updates installed").replace("%1", &n.to_string())
    };
    let shown = 5;
    let mut body = last.updated.iter().take(shown).map(String::as_str).collect::<Vec<_>>().join(", ");
    if n > shown {
        let _ = write!(body, " (+{})", n - shown);
    }
    if last.reboot {
        let _ = write!(body, "\n{}", crate::i18n::tr("Restart the computer when convenient to finish."));
    }
    (title, body)
}

fn notify(last: &Last) {
    let (title, body) = message(last);
    let urgency = if last.failed.is_some() { "normal" } else { "low" };
    let _ = std::process::Command::new("notify-send")
        .args(["-a", "Arrivage", "-i", "fili-update", "-u", urgency, &title, &body])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_from_the_auto_table() {
        assert_eq!(parse(""), Settings::default());
        let s = parse("[window]\nidle = false\n[auto]\nfrequency = \"weekly\" # once a week\nidle = false\nnotify = false\n");
        assert_eq!((s.every, s.idle, s.notify, s.enabled), (7 * DAY, false, false, true));
        assert!(!parse("[auto]\nenabled = false\n").enabled);
        assert_eq!(parse("[auto]\nfrequency = \"hourly\"\n").every, DAY, "an unknown frequency is ignored");
    }

    #[test]
    fn one_key_written_the_rest_kept() {
        assert_eq!(set_key("", "auto", "enabled", "true"), "[auto]\nenabled = true\n");
        let text = "[theme]\nbase = \"night\"\n\n[auto]\nenabled = false\nidle = true\n\n[debug]\nincidents = \"off\"\n";
        let new = set_key(text, "auto", "enabled", "true");
        assert_eq!(new, text.replace("enabled = false", "enabled = true"));
        let added = set_key(text, "auto", "frequency", "\"weekly\"");
        assert!(added.contains("idle = true\nfrequency = \"weekly\"\n\n[debug]"), "{added}");
        assert!(set_key("[theme]\nbase = 1\n", "auto", "idle", "false").ends_with("base = 1\n\n[auto]\nidle = false\n"));
    }

    #[test]
    fn consent_is_per_user() {
        assert!(consented_in("1000 alice\n1001 bob\n", 1001));
        assert!(!consented_in("1000 alice\n", 100));
        assert!(!consented_in("", 1000));
    }

    #[test]
    fn due_daily_with_slack_and_sooner_after_a_failure() {
        let ok = |tried| Last { tried, ok: true, ..Default::default() };
        assert!(due(None, DAY, 0));
        assert!(!due(Some(&ok(1000)), DAY, 1000 + DAY - SLACK - 1));
        assert!(due(Some(&ok(1000)), DAY, 1000 + DAY - SLACK));
        let failed = Last { tried: 1000, ..Default::default() };
        assert!(due(Some(&failed), DAY, 1000 + RETRY));
        assert!(!due(Some(&failed), DAY, 1000 + RETRY - 1));
    }

    #[test]
    fn conditions_in_order() {
        let base =
            || Conditions { settings: Settings::default(), consented: true, last: None, now: 10 * DAY, mains: true, idle: true };
        assert_eq!(blocked(&base()), None);
        let mut c = base();
        c.settings.enabled = false;
        assert_eq!(blocked(&c), Some(Outcome::Off), "the user's switch wins over the consent");
        let mut c = base();
        c.consented = false;
        assert_eq!(blocked(&c), Some(Outcome::NoConsent), "never without the consent of an administrator");
        let mut c = base();
        c.mains = false;
        assert_eq!(blocked(&c), Some(Outcome::OnBattery));
        c.settings.on_battery = true;
        assert_eq!(blocked(&c), None);
        let mut c = base();
        c.idle = false;
        assert_eq!(blocked(&c), Some(Outcome::NotIdle));
        c.settings.idle = false;
        assert_eq!(blocked(&c), None, "the hourly tick counts when idle is not asked");
    }

    #[test]
    fn mains_power_and_device_batteries() {
        let root = std::env::temp_dir().join(format!("fili-update-power-{}", std::process::id()));
        let supply = |name: &str, files: &[(&str, &str)]| {
            let d = root.join(name);
            std::fs::create_dir_all(&d).unwrap();
            for (f, v) in files {
                std::fs::write(d.join(f), v).unwrap();
            }
        };
        assert!(on_mains(&root), "no power supply at all: a desktop");
        supply("hid-mouse", &[("type", "Battery"), ("scope", "Device")]);
        assert!(on_mains(&root), "the battery of a mouse does not count");
        supply("BAT0", &[("type", "Battery")]);
        supply("ADP1", &[("type", "Mains"), ("online", "0")]);
        assert!(!on_mains(&root));
        std::fs::write(root.join("ADP1/online"), "1\n").unwrap();
        assert!(on_mains(&root));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn notification_lists_a_few_packages_and_the_restart() {
        let last = Last { ok: true, updated: (1..=7).map(|i| format!("p{i}")).collect(), reboot: true, ..Default::default() };
        let (title, body) = message(&last);
        assert!(title.contains('7'));
        assert!(body.starts_with("p1, p2, p3, p4, p5 (+2)"), "{body}");
        assert!(body.contains("Restart"));
        let failed = Last { failed: Some("the disk is full".into()), ..Default::default() };
        assert!(message(&failed).1.starts_with("the disk is full"));
    }
}
