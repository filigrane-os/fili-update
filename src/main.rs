//! Arrivage (fili-update): the updates of Filigrane. See `README.md`.

mod agent;
mod apply;
mod auto;
// The cxx-qt bridge: its generated glue is unsafe by nature (cxx-qt-build accepts no attribute on the bridge itself, hence
// on the module); the hand-written code of the file has no unsafe block
// on the module); the generated constructor returns a Box, as cxx-qt requires
#[allow(unsafe_code, clippy::unnecessary_box_returns)]
mod bridge;
mod channel;
mod context;
mod ctl;
mod desktop;
mod distro;
mod finish;
mod gui;
mod i18n;
mod incident;
mod logs;
mod progress;
mod report;
mod restricted;
mod run;
mod state;
// The FFI calls without a safe wrapper (libc, a Qt symbol): the only unsafe code outside the cxx-qt bridge
#[allow(unsafe_code)]
mod sys;
mod theme;
mod window;
mod xbps;

use fili_ui as _;

use report::{Action, Item, Report, Source};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: fili-update [--no-header] [--no-footer]        open the window
       fili-update check [--refresh] [--json] | apply [--yes] | status [--json]
       fili-update channel [get [--json] | set stable|test|dev]
       fili-update auto [status [--json] | on | off | set KEY VALUE | tick [--idle] [--dry-run]]
       fili-update ctl [--pid PID] action NAME | state | actions";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flags: Vec<&str> = args.iter().skip(1).map(String::as_str).collect();
    let only = |known: &[&str]| flags.iter().all(|f| known.contains(f));
    let flag = |name: &str| flags.contains(&name);
    // No command, only flags of the window (--no-header, --shot FILE…)
    if args.first().is_none_or(|a| a.starts_with("--") && a != "--help" && a != "--version") {
        gui::run();
    }
    let ok = match args.first().map(String::as_str) {
        Some("-V" | "--version") => {
            println!("fili-update {}", env!("CARGO_PKG_VERSION"));
            true
        }
        Some("-h" | "--help") => {
            println!("{USAGE}");
            true
        }
        Some("ctl") => match ctl::client(&args[1..]) {
            Ok(answer) => {
                println!("{answer}");
                true
            }
            Err(e) => {
                eprintln!("fili-update ctl: {e}");
                false
            }
        },
        Some("check") if only(&["--refresh", "--json"]) => show(flag("--refresh"), flag("--json")),
        Some("apply") if only(&["--yes", "--progress"]) => install(flag("--yes"), flag("--progress")),
        Some("status") if only(&["--json"]) => status(flag("--json")),
        Some("channel") => match flags.as_slice() {
            [] | ["get"] => channel_get(false),
            ["get", "--json"] | ["--json"] => channel_get(true),
            ["set", name] if channel::NAMES.contains(name) => channel_set(name),
            _ => return usage(),
        },
        Some("auto") => match flags.as_slice() {
            [] | ["status"] => auto_status(false),
            ["status", "--json"] => auto_status(true),
            ["on"] => auto_switch(true),
            ["off"] => auto_switch(false),
            ["set", key, value] => auto_set(key, value),
            ["tick", rest @ ..] if rest.iter().all(|f| ["--idle", "--dry-run"].contains(f)) => {
                let (idle, dry_run) = (rest.contains(&"--idle"), rest.contains(&"--dry-run"));
                let outcome = auto::tick(idle, dry_run, || Report::new(check(true)));
                println!("{}", outcome.text());
                if matches!(outcome, auto::Outcome::Installed(_) | auto::Outcome::Failed(_)) && !dry_run {
                    refresh_bar();
                }
                !matches!(outcome, auto::Outcome::Failed(_))
            }
            _ => return usage(),
        },
        _ => return usage(),
    };
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn channel_get(json: bool) -> bool {
    let tool = home().join(".local/bin/fili-restricted");
    let status = channel::status(distribution(&tool).as_deref());
    if json {
        println!("{}", serde_json::to_string(&status).expect("plain data"));
        return true;
    }
    println!("{}", status.channel);
    if let Some(why) = &status.mismatch {
        eprintln!("note: {why}");
    }
    true
}

/// The clone is checked first: nothing changes when it cannot follow. Then the packages (administrator), then the clone.
fn channel_set(name: &str) -> bool {
    let tool = home().join(".local/bin/fili-restricted");
    let clone = distribution(&tool);
    let plan = match clone.as_deref().map(|dir| channel::plan_clone(dir, name)).transpose() {
        Ok(plan) => plan.unwrap_or(channel::Clone::Nothing),
        Err(why) => {
            eprintln!("fili-update channel: {why}");
            return false;
        }
    };
    if channel::packages() != name {
        let helper = apply::helper();
        if !helper.exists() {
            eprintln!("fili-update channel: {} is not installed (sudo make install): nothing was changed", helper.display());
            return false;
        }
        let done = std::process::Command::new(apply::pkexec()).arg(&helper).args(["channel", name]).status();
        if !done.is_ok_and(|s| s.success()) {
            eprintln!("fili-update channel: the channel of the packages was not changed");
            return false;
        }
    }
    println!("Packages: {name} channel");
    match (plan, clone.as_deref()) {
        (channel::Clone::Switch, Some(dir)) => match channel::switch_clone(dir, name) {
            Ok(()) => println!("Filigrane: on the branch {}", channel::branch(name)),
            Err(why) => {
                eprintln!("fili-update channel: the clone of Filigrane stays where it is: {why}");
                return false;
            }
        },
        (channel::Clone::Missing, _) => {
            println!("Filigrane: the branch {} is not published yet, the clone stays where it is", channel::branch(name));
        }
        _ => {}
    }
    println!("Run `fili-update check --refresh` to see what the {name} channel brings");
    true
}

fn auto_status(json: bool) -> bool {
    let s = auto::settings();
    let consented = auto::consented();
    let last = auto::last();
    if json {
        let value = serde_json::json!({
            "on": s.enabled && consented,
            "enabled": s.enabled,
            "consented": consented,
            "frequency": auto::frequency(&s),
            "idle": s.idle,
            "on_battery": s.on_battery,
            "notify": s.notify,
            "last": last,
        });
        println!("{value}");
        return true;
    }
    let state = match (s.enabled, consented) {
        (true, true) => "on",
        (false, _) => "off",
        (true, false) => "off (not confirmed by an administrator: fili-update auto on)",
    };
    println!("Automatic updates: {state}");
    println!(
        "Frequency: {}, {}{}",
        auto::frequency(&s),
        if s.idle { "when the session is idle" } else { "at any time" },
        if s.on_battery { "" } else { ", on mains power" }
    );
    if let Some(last) = last {
        let ago = state::epoch().saturating_sub(last.tried) / 3600;
        match &last.failed {
            Some(why) => println!("Last try: {ago} hour(s) ago, failed: {why}"),
            None => println!("Last try: {ago} hour(s) ago, {} package(s) installed", last.updated.len()),
        }
    }
    true
}

/// On: the administrator confirms once (polkit rule written by the helper). Off: the user's setting is enough; the
/// helper also takes the rule away, and turning off still holds when its password is refused.
fn auto_switch(on: bool) -> bool {
    if !on && let Err(e) = auto::write_setting("enabled", "false") {
        eprintln!("fili-update auto: {e}");
        return false;
    }
    let helper = apply::helper();
    let consent =
        std::process::Command::new(apply::pkexec()).arg(&helper).args(["auto-consent", if on { "on" } else { "off" }]).status();
    let consent = helper.exists() && consent.is_ok_and(|s| s.success());
    if on {
        if !consent {
            eprintln!("fili-update auto: not confirmed by an administrator: automatic updates stay off");
            return false;
        }
        if let Err(e) = auto::write_setting("enabled", "true") {
            eprintln!("fili-update auto: {e}");
            return false;
        }
    }
    println!("Automatic updates: {}", if on { "on" } else { "off" });
    true
}

fn auto_set(key: &str, value: &str) -> bool {
    let value = match (key, value) {
        ("frequency", "daily" | "weekly") => format!("\"{value}\""),
        ("idle" | "on_battery" | "notify", "true" | "false") => value.to_owned(),
        _ => {
            eprintln!("fili-update auto set: frequency daily|weekly, idle|on_battery|notify true|false");
            return false;
        }
    };
    match auto::write_setting(key, &value) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("fili-update auto set: {e}");
            false
        }
    }
}

fn show(refresh: bool, json: bool) -> bool {
    let report = Report::new(check(refresh));
    if json {
        println!("{}", serde_json::to_string(&report).expect("the report is plain data"));
    } else {
        print!("{}", text(&report));
    }
    report.sources.iter().all(|s| s.error.is_none())
}

/// Always from a fresh check; asks before changing anything unless `yes`.
fn install(yes: bool, progress: bool) -> bool {
    let report = Report::new(check(true));
    let _ = write!(std::io::stdout(), "{}", text(&report));
    // Without a current package list there is no upgrade; the other sources can fail on their own
    if report.sources.iter().any(|s| s.id == "packages" && s.error.is_some()) {
        return false;
    }
    if report.count == 0 {
        return true;
    }
    if !yes && !confirmed() {
        println!("Cancelled");
        return true;
    }
    let tool = home().join(".local/bin/fili-restricted");
    let done =
        apply::apply(&report, &apply::Context { clone: distribution(&tool), restricted_tool: tool, progress, automatic: false });
    refresh_bar();
    done
}

/// The bar counts again; nothing to do on a session without the fili-shell
fn refresh_bar() {
    let shell = home().join(".local/bin/fili-shell");
    let _ = std::process::Command::new(shell)
        .args(["bar", "refresh", "16"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn confirmed() -> bool {
    print!("Install? [y/N] ");
    let mut answer = String::new();
    std::io::stdout().flush().and_then(|()| std::io::stdin().read_line(&mut answer)).is_ok() && matches!(answer.trim(), "y" | "Y")
}

fn status(json: bool) -> bool {
    let last = state::read();
    let restart = last.as_ref().is_some_and(|l| l.restart_pending(&state::boot_id()));
    if json {
        println!("{}", serde_json::json!({ "last": last, "restart": restart }));
        return true;
    }
    let Some(last) = last else {
        println!("No update made with fili-update yet");
        return true;
    };
    println!("Last update: {} day(s) ago", state::epoch().saturating_sub(last.when) / 86400);
    if let Some(number) = last.snapshot {
        println!("Snapshot taken before it: {number}");
    }
    if let Some(why) = last.failed {
        println!("It failed: {why}");
    }
    if restart {
        println!("Restart the computer to finish it");
    }
    true
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

/// The sources present on this machine, read side by side: most of the time is spent waiting for the network.
fn check(refresh: bool) -> Vec<Source> {
    let home = home();
    let cache = std::env::var_os("XDG_CACHE_HOME").map_or_else(|| home.join(".cache"), PathBuf::from);
    let cache = cache.join("filigrane/fili-update");
    let tool = home.join(".local/bin/fili-restricted");
    let clone = distribution(&tool);
    std::thread::scope(|s| {
        let packages = s.spawn(|| xbps::check(refresh));
        let built = tool.exists().then(|| s.spawn(|| restricted::check(&tool, refresh)));
        let distro = clone.as_deref().map(|dir| s.spawn(move || distro::check(dir, refresh)));
        let agents = s.spawn(|| agent::check(&home, &cache, refresh));
        let join = |h: std::thread::ScopedJoinHandle<'_, Source>| h.join().expect("a source panicked");
        let mut all = vec![join(packages)];
        all.extend(built.map(join));
        all.extend(distro.map(join));
        all.extend(agents.join().expect("a source panicked"));
        all
    })
}

/// `FILIGRANE_DIR`, or the clone `fili-restricted` is linked from. `None` without a git clone.
fn distribution(tool: &Path) -> Option<PathBuf> {
    let dir = std::env::var_os("FILIGRANE_DIR").map(PathBuf::from).or_else(|| {
        let real = std::fs::canonicalize(tool).ok()?;
        // <clone>/dotfiles/home/.local/bin/fili-restricted
        real.ancestors().nth(5).map(Path::to_path_buf)
    })?;
    dir.join(".git").exists().then_some(dir)
}

fn text(report: &Report) -> String {
    let mut out = String::new();
    for source in &report.sources {
        if source.items.is_empty() && source.error.is_none() {
            continue;
        }
        let _ = writeln!(out, "{} ({})", title(source.id), source.pending());
        for item in &source.items {
            let _ = writeln!(out, "  {}", line(source.id, item));
        }
        if let Some(why) = &source.blocked {
            let _ = writeln!(out, "  not applicable: {why}");
        }
        if let Some(why) = &source.error {
            let _ = writeln!(out, "  error: {why}");
        }
    }
    if report.count == 0 {
        out += "Nothing to install\n";
        return out;
    }
    let _ = write!(out, "{} update(s), {} to download", report.count, size(i64::try_from(report.download).unwrap_or(i64::MAX)));
    let sign = if report.disk_delta > 0 { "+" } else { "" };
    let _ = writeln!(out, ", {sign}{} on disk", size(report.disk_delta));
    if report.reboot {
        out += "A restart will be needed\n";
    }
    out
}

fn title(id: &str) -> &str {
    match id {
        "packages" => "Packages",
        "restricted" => "Restricted packages",
        "distribution" => "Filigrane",
        "agents" => "AI agents",
        other => other,
    }
}

fn line(source: &str, item: &Item) -> String {
    let new = item.new.as_deref().unwrap_or("");
    if source == "distribution" {
        return format!("{new} {}", item.name);
    }
    let mut line = match (item.action, &item.current) {
        (Some(Action::Remove), current) => format!("{} {} (removed)", item.name, current.as_deref().unwrap_or("")),
        (Some(Action::Install), _) => format!("{} {new} (new)", item.name),
        (action, current) => {
            let held = if action == Some(Action::Hold) { " (held)" } else { "" };
            format!("{} {} -> {new}{held}", item.name, current.as_deref().unwrap_or("?"))
        }
    };
    if let Some(bytes) = item.download {
        let _ = write!(line, "  {}", size(i64::try_from(bytes).unwrap_or(i64::MAX)));
    }
    line
}

fn size(bytes: i64) -> String {
    // Display only, to one decimal: the precision lost above 2^52 bytes does not show
    #[allow(clippy::cast_precision_loss)]
    let n = bytes.unsigned_abs() as f64;
    let sign = if bytes < 0 { "-" } else { "" };
    match n {
        n if n >= 1e9 => format!("{sign}{:.1} GB", n / 1e9),
        n if n >= 1e6 => format!("{sign}{:.1} MB", n / 1e6),
        n if n >= 1e3 => format!("{sign}{:.0} kB", n / 1e3),
        n => format!("{sign}{n:.0} B"),
    }
}
