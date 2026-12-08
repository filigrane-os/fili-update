//! Arrivage (fili-update): the updates of Filigrane. See `README.md`.

mod agent;
mod apply;
mod bridge;
mod context;
mod ctl;
mod distro;
mod gui;
mod i18n;
mod incident;
mod logs;
mod progress;
mod report;
mod restricted;
mod run;
mod state;
mod theme;
mod window;
mod xbps;

use fili_ui as _;

use report::{Action, Item, Report, Source};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: fili-update [--no-header] [--no-footer]        open the window
       fili-update check [--refresh] [--json] | apply [--yes] | status [--json]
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
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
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
    let done = apply::apply(&report, &apply::Context { clone: distribution(&tool), restricted_tool: tool, progress });
    // The bar counts again; nothing to do on a session without the fili-shell
    let shell = home().join(".local/bin/fili-shell");
    let _ = std::process::Command::new(shell)
        .args(["bar", "refresh", "16"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    done
}

fn confirmed() -> bool {
    print!("Install? [y/N] ");
    let mut answer = String::new();
    std::io::stdout().flush().and_then(|_| std::io::stdin().read_line(&mut answer)).is_ok() && matches!(answer.trim(), "y" | "Y")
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
        out += &format!("{} ({})\n", title(source.id), source.pending());
        for item in &source.items {
            out += &format!("  {}\n", line(source.id, item));
        }
        if let Some(why) = &source.blocked {
            out += &format!("  not applicable: {why}\n");
        }
        if let Some(why) = &source.error {
            out += &format!("  error: {why}\n");
        }
    }
    if report.count == 0 {
        out += "Nothing to install\n";
        return out;
    }
    out += &format!("{} update(s), {} to download", report.count, size(report.download as i64));
    let sign = if report.disk_delta > 0 { "+" } else { "" };
    out += &format!(", {sign}{} on disk\n", size(report.disk_delta));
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
        line += &format!("  {}", size(bytes as i64));
    }
    line
}

fn size(bytes: i64) -> String {
    let n = bytes.unsigned_abs() as f64;
    let sign = if bytes < 0 { "-" } else { "" };
    match n {
        n if n >= 1e9 => format!("{sign}{:.1} GB", n / 1e9),
        n if n >= 1e6 => format!("{sign}{:.1} MB", n / 1e6),
        n if n >= 1e3 => format!("{sign}{:.0} kB", n / 1e3),
        n => format!("{sign}{n:.0} B"),
    }
}
