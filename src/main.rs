//! Arrivage (fili-update): the updates of Filigrane. See `README.md`.

mod agent;
mod distro;
mod report;
mod restricted;
mod run;
mod xbps;

use report::{Action, Item, Report, Source};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: fili-update check [--refresh] [--json]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let known = |a: &String| a == "--refresh" || a == "--json";
    if args.first().map(String::as_str) != Some("check") || !args[1..].iter().all(known) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let flag = |name: &str| args.iter().any(|a| a == name);
    let report = Report::new(check(flag("--refresh")));
    if flag("--json") {
        println!("{}", serde_json::to_string(&report).expect("the report is plain data"));
    } else {
        print!("{}", text(&report));
    }
    if report.sources.iter().any(|s| s.error.is_some()) { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// The sources present on this machine, read side by side: most of the time is spent waiting for the network.
fn check(refresh: bool) -> Vec<Source> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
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
        out += "Nothing to update\n";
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
