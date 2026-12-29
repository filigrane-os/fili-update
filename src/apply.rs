//! Installing what `check` found: packages first, then what is built or fetched as the user.

use crate::progress::Tracker;
use crate::report::Item;
use crate::report::{Report, Source};
use crate::{distro, finish, incident, state};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Free space kept beyond what the transaction needs.
const MARGIN: u64 = 500_000_000;
const LOG_LINES: usize = 200;

/// A line for whoever listens. The window reads them through a pipe: if it goes away, the update must still finish.
macro_rules! say {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}
macro_rules! warn {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub struct Context {
    pub restricted_tool: PathBuf,
    pub clone: Option<PathBuf>,
    /// Writes `@progress` lines for the window
    pub progress: bool,
    /// An automatic update (src/auto.rs): the helper's `auto-upgrade`, which polkit lets through without a password once
    /// the user turned automatic updates on
    pub automatic: bool,
}

pub fn helper() -> PathBuf {
    if let Some(path) = std::env::var_os("FILI_UPDATE_HELPER") {
        return path.into();
    }
    let system = Path::new("/usr/libexec/fili-update-helper");
    if system.exists() { system.into() } else { "/usr/local/libexec/fili-update-helper".into() }
}

pub fn pkexec() -> std::ffi::OsString {
    std::env::var_os("FILI_UPDATE_PKEXEC").unwrap_or_else(|| "pkexec".into())
}

/// The name of the package a line of `xbps-install` reports as done.
pub fn done(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("Removed `") {
        return rest.strip_suffix("' successfully.");
    }
    line.strip_suffix(": updated successfully.").or_else(|| line.strip_suffix(": installed successfully."))
}

/// The download progress, which xbps repeats on a new line each time when it does not write to a terminal. The line
/// closing each download ("avg rate") stays.
pub fn progress(line: &str) -> bool {
    line.contains("%] ") && line.contains(" ETA: ")
}

/// A failed transaction in plain words.
pub fn explain(code: i32, log: &[String]) -> &'static str {
    let says = |words: &str| log.iter().any(|l| l.to_ascii_lowercase().contains(words));
    if says("no space left") || code == 28 {
        "the disk is full"
    } else if says("failed to lock") || says("resource temporarily unavailable") {
        "another package operation is running"
    } else if says("failed to fetch") || says("failed to download") {
        "a download failed (network or mirror)"
    } else if says("unresolved") || says("broken, unresolvable") || says("conflicting") {
        "packages conflict or a dependency is missing"
    } else {
        "the package manager failed"
    }
}

/// Bytes available on `/`.
fn free() -> Option<u64> {
    let out = crate::run::output(Command::new("df").args(["-P", "-B1", "/"])).ok()?;
    out.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()
}

pub fn enough_space(report: &Report, free: u64) -> bool {
    free >= report.download + report.disk_delta.max(0).unsigned_abs() + MARGIN
}

enum Upgrade {
    Done,
    /// The password was not given: nothing happened, nothing to report.
    Refused,
    Failed(&'static str, Vec<String>),
}

fn upgrade(items: &[Item], total: usize, show: bool, automatic: bool, snapshot: &mut Option<u32>) -> Upgrade {
    let mut tracker = Tracker::new(items, total);
    let verb = if automatic { "auto-upgrade" } else { "upgrade" };
    let child = Command::new(pkexec()).arg(helper()).arg(verb).stdout(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(e) => return Upgrade::Failed("the update could not be started", vec![e.to_string()]),
    };
    let mut log = Vec::new();
    let mut count = 0;
    let reader = BufReader::new(child.stdout.take().expect("piped"));
    // Bytes, not `lines()`: a line that is not UTF-8 must not stop the reading
    for line in reader.split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line).into_owned();
        if let Some(number) = line.strip_prefix("@snapshot ") {
            *snapshot = number.trim().parse().ok();
            say!("Snapshot {number} taken");
        } else if line == "@no-snapshot" {
            say!("No snapshot: snapper is not configured for /");
        } else if line == "@snapshot-failed" {
            let _ = child.wait();
            return Upgrade::Failed("the snapshot failed, nothing was changed", log);
        } else {
            if show && let Some(s) = tracker.read(&line) {
                say!("@progress {} {} {} {}", s.phase, s.permille, s.done, s.total);
            }
            if progress(&line) {
                continue;
            }
            if done(&line).is_some() {
                count += 1;
                say!("[{count}/{total}] {line}");
            } else {
                say!("{line}");
            }
            log.push(line);
            if log.len() > LOG_LINES {
                log.remove(0);
            }
        }
    }
    match child.wait().ok().and_then(|s| s.code()) {
        Some(0) => Upgrade::Done,
        Some(126 | 127) if log.is_empty() => Upgrade::Refused,
        code => Upgrade::Failed(explain(code.unwrap_or(-1), &log), log),
    }
}

fn succeeds(command: &mut Command) -> bool {
    command.status().is_ok_and(|s| s.success())
}

fn source<'a>(report: &'a Report, id: &str) -> Option<&'a Source> {
    report.sources.iter().find(|s| s.id == id && s.pending() > 0)
}

/// Returns whether everything that could be applied was.
pub fn apply(report: &Report, context: &Context) -> bool {
    if let Some(free) = free()
        && !enough_space(report, free)
    {
        warn!("Not enough free space on /: nothing was changed");
        return false;
    }
    // pkexec answers the same code for a missing program and for a refused password
    let privileged = source(report, "packages").is_some() || source(report, "restricted").is_some();
    if privileged && !helper().exists() {
        warn!("{} is not installed (sudo make install): nothing was changed", helper().display());
        return false;
    }
    let mut last = state::Last::now();
    let mut failures: Vec<&str> = Vec::new();

    if let Some(packages) = source(report, "packages") {
        match upgrade(&packages.items, packages.pending(), context.progress, context.automatic, &mut last.snapshot) {
            Upgrade::Done => last.reboot = packages.items.iter().any(|i| i.reboot),
            Upgrade::Refused => {
                warn!("Authentication refused: nothing was changed");
                return false;
            }
            Upgrade::Failed(why, log) => {
                warn!("Update failed: {why}");
                incident::record(&format!("Update failed: {why}"), &log);
                last.failed = Some(why.to_owned());
                state::write(&last);
                // The rest builds on an up to date system
                return false;
            }
        }
    }
    // What follows reports no progress of its own
    if context.progress && ["restricted", "distribution", "agents"].iter().any(|id| source(report, id).is_some()) {
        say!("@progress other 0 0 0");
    }
    if source(report, "restricted").is_some() {
        let mut install = pkexec();
        install.push(" ");
        install.push(helper());
        install.push(" local");
        let mut command = Command::new(&context.restricted_tool);
        if !succeeds(command.arg("update").env("FILI_RESTRICTED_INSTALL", install)) {
            failures.push("restricted packages");
        }
    }
    if let (Some(distro), Some(dir)) = (source(report, "distribution"), &context.clone) {
        let old = distro::head(dir).unwrap_or_default();
        if let Some(why) = &distro.blocked {
            say!("Filigrane not updated: {why}");
        } else if !succeeds(Command::new("git").arg("-C").arg(dir).args(["pull", "--ff-only"])) {
            failures.push("Filigrane");
        } else if let Some(options) = distro::left_to_do(dir, &old, &finish::packaged) {
            // The window reads the command after "To finish, run: " (qml/Main.qml)
            say!("Filigrane fetched. To finish, run: {}{options}", dir.join("bootstrap.sh").display());
        } else {
            say!("Filigrane updated");
        }
    }
    if source(report, "agents").is_some() && !succeeds(Command::new("fili-ai").arg("update")) {
        failures.push("AI agents");
    }

    last.failed = (!failures.is_empty()).then(|| format!("not updated: {}", failures.join(", ")));
    state::write(&last);
    if let Some(why) = &last.failed {
        warn!("{why}");
    }
    if last.reboot {
        say!("Restart the computer to finish the update");
    }
    last.failed.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packages_reported_done() {
        assert_eq!(done("foo-1_1: updated successfully."), Some("foo-1_1"));
        assert_eq!(done("bar-2_1: installed successfully."), Some("bar-2_1"));
        assert_eq!(done("Removed `old-1_1' successfully."), Some("old-1_1"));
        assert_eq!(done("foo-1_1: unpacking ..."), None);
    }

    #[test]
    fn download_progress_is_left_out() {
        assert!(progress("foo.xbps: [30MB 47%] 681KB/s ETA: 00m24s"));
        assert!(!progress("foo.xbps: 30MB [avg rate: 796KB/s]"));
        assert!(!progress("foo-1_1: updated successfully."));
    }

    #[test]
    fn failures_in_plain_words() {
        let log = |l: &str| vec![l.to_owned()];
        assert_eq!(explain(1, &log("write: No space left on device")), "the disk is full");
        assert_eq!(explain(11, &log("ERROR: [reposync] failed to fetch file")), "a download failed (network or mirror)");
        assert_eq!(
            explain(8, &log("Transaction aborted due to unresolved shlibs.")),
            "packages conflict or a dependency is missing"
        );
        assert_eq!(explain(1, &[]), "the package manager failed");
    }

    #[test]
    fn space_counts_download_growth_and_margin() {
        let mut report = Report::new(Vec::new());
        (report.download, report.disk_delta) = (100, 50);
        assert!(enough_space(&report, MARGIN + 150));
        assert!(!enough_space(&report, MARGIN + 149));
    }
}
