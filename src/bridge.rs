// Objects exposed to QML (module Fili.Update): Fili, the environment (live theme, translations, window management, as in
// every fili-* application), and Updates, which runs `fili-update check` and `apply` and reports what they say.
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, light, READ, NOTIFY = theme_changed)]
        #[qproperty(QString, accent, READ, NOTIFY = theme_changed)]
        // Counts the changes of the settings files (fili-update.toml, theme.toml): bindings that read it, and the
        // headless header (Main.qml, onThemeChanged), follow a change made while the window is open
        #[qproperty(i32, settings_rev, cxx_name = "settingsRev", READ, NOTIFY = theme_changed)]
        #[qproperty(bool, key_nav, cxx_name = "keyNav")]
        type Fili = super::FiliRust;

        #[qsignal]
        #[cxx_name = "themeChanged"]
        fn theme_changed(self: Pin<&mut Fili>);
        // Command of `fili-update ctl` (the menu of the fili-bar, the assistant): number to reply with, verb, argument
        #[qsignal]
        fn command(self: Pin<&mut Fili>, id: i32, verb: &QString, arg: &QString);
        // Answer to a command (see Main.qml, onCommand)
        #[qinvokable]
        fn reply(self: &Fili, id: i32, answer: &QString);

        #[qinvokable]
        #[cxx_name = "themeJson"]
        fn theme_json(self: &Fili) -> QString;
        #[qinvokable]
        fn tr(self: &Fili, text: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "windowControl"]
        fn window_control(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowState"]
        fn window_state(self: &Fili) -> QString;
        #[qinvokable]
        fn header(self: &Fili) -> bool;
        #[qinvokable]
        fn footer(self: &Fili) -> bool;
        #[qinvokable]
        fn attention(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowButtons"]
        fn window_buttons(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setWindowButtons"]
        fn set_window_buttons(self: &Fili, on: bool);
        #[qinvokable]
        #[cxx_name = "windowAction"]
        fn window_action(self: &Fili, name: &QString) -> bool;
        // Small interface state kept between two launches, value as text, empty when absent
        #[qinvokable]
        #[cxx_name = "uiState"]
        fn ui_state(self: &Fili, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setUiState"]
        fn set_ui_state(self: &Fili, key: &QString, value: &QString);
        // About card: rows [[label, value]] as JSON
        #[qinvokable]
        #[cxx_name = "aboutRows"]
        fn about_rows(self: &Fili) -> QString;
        // The application a package brings, {"name", "icon": a URL or null}, "null" for a library, the kernel…
        #[qinvokable]
        #[cxx_name = "packageApp"]
        fn package_app(self: &Fili, package: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "copyText"]
        fn copy_text(self: &Fili, text: &QString);
        // Debug panel (src/logs.rs): the log entries after number `since` as JSON {"seq": last number, "entries": [[level,
        // text], ...]} (level 0 debug, 1 info, 2 warning, 3 error), the file of the log, a way to empty the panel, the file
        // opened by its application, and "Ask Lia": records an incident and asks Lia to look at it (its id, "" on failure)
        #[qinvokable]
        fn logs(self: &Fili, since: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "logFile"]
        fn log_file(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "clearLogs"]
        fn clear_logs(self: &Fili);
        #[qinvokable]
        #[cxx_name = "openPath"]
        fn open_path(self: &Fili, path: &QString);
        // "Ask Lia" header button: `fili-ai here` shows the small field of Lia scoped to this application; the button
        // shows only where the assistant (`fili-ai-daemon`) is installed
        #[qinvokable]
        #[cxx_name = "askLia"]
        fn ask_lia(self: &Fili);
        #[qinvokable]
        #[cxx_name = "liaAvailable"]
        fn lia_available(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "reportProblem"]
        fn report_problem(self: &Fili, text: &QString) -> QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        // Answer of `check --json`, "null" until the first one
        #[qproperty(QString, report, READ, NOTIFY = changed)]
        // Answer of `status --json`: {last, restart}
        #[qproperty(QString, status, READ, NOTIFY = changed)]
        #[qproperty(bool, checking, READ, NOTIFY = changed)]
        #[qproperty(bool, installing, READ, NOTIFY = changed)]
        // "download" (bytes), "install" (packages), "other" (nothing to count), empty before the first report
        #[qproperty(QString, phase, READ, NOTIFY = changed)]
        // The whole upgrade from 0 to 1, and how far the current phase is
        #[qproperty(f64, fraction, READ, NOTIFY = changed)]
        #[qproperty(f64, done, READ, NOTIFY = changed)]
        #[qproperty(f64, total, READ, NOTIFY = changed)]
        // What the installation says, as text
        #[qproperty(QString, output, READ, NOTIFY = changed)]
        // Why the last installation or check failed, empty when it did not
        #[qproperty(QString, problem, READ, NOTIFY = changed)]
        // Answer of `channel get --json`: {channel, branch, expected, mismatch}
        #[qproperty(QString, channel, READ, NOTIFY = changed)]
        // Answer of `auto status --json`: {on, enabled, consented, frequency, idle, on_battery, notify, last}
        #[qproperty(QString, automatic, READ, NOTIFY = changed)]
        // A setting is being changed (the password window of a channel or of the automatic updates may be open)
        #[qproperty(bool, configuring, READ, NOTIFY = changed)]
        type Updates = super::UpdatesRust;

        #[qsignal]
        fn changed(self: Pin<&mut Updates>);
        // An installation ended; `ok` when everything that could be applied was
        #[qsignal]
        fn finished(self: Pin<&mut Updates>, ok: bool);

        #[qinvokable]
        fn check(self: Pin<&mut Updates>);
        #[qinvokable]
        fn install(self: Pin<&mut Updates>);
        #[qinvokable]
        #[cxx_name = "publishContext"]
        fn publish_context(self: &Updates, state: &QString);
        // `channel set NAME`, `auto on|off`, `auto set KEY VALUE`, then the settings are read again; `problem` says why
        // a change did not happen
        #[qinvokable]
        #[cxx_name = "setChannel"]
        fn set_channel(self: Pin<&mut Updates>, name: &QString);
        #[qinvokable]
        #[cxx_name = "setAutomatic"]
        fn set_automatic(self: Pin<&mut Updates>, on: bool);
        #[qinvokable]
        #[cxx_name = "setAutomaticOption"]
        fn set_automatic_option(self: Pin<&mut Updates>, key: &QString, value: &QString);
    }

    impl cxx_qt::Initialize for Fili {}
    impl cxx_qt::Threading for Fili {}
    impl cxx_qt::Initialize for Updates {}
    impl cxx_qt::Threading for Updates {}
}

use std::{
    io::{BufRead, Read},
    path::PathBuf,
    pin::Pin,
    process::Command,
};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::{context, i18n, theme, window};

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

fn state_dir() -> PathBuf {
    PathBuf::from(std::env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{}/.local/state", home()))).join("filigrane")
}

fn ui_file() -> PathBuf {
    state_dir().join("fili-update-ui")
}

// `key=value` lines: reading of a key
fn ui_get(text: &str, key: &str) -> String {
    text.lines().find_map(|l| l.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v.trim().to_string())).unwrap_or_default()
}

// The same text with the key set (or removed when the value is empty)
fn ui_set(text: &str, key: &str, value: &str) -> String {
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let (key, value) = (clean(key).replace('=', "-"), clean(value));
    let mut lines: Vec<String> =
        text.lines().filter(|l| l.split_once('=').is_none_or(|(k, _)| k != key)).map(String::from).collect();
    if !value.trim().is_empty() {
        lines.push(format!("{key}={}", value.trim()));
    }
    lines.sort();
    if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" }
}

fn ui_store(key: &str, value: &str) {
    let path = ui_file();
    let text = ui_set(&std::fs::read_to_string(&path).unwrap_or_default(), key, value);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, text);
}

// State of fili-theme ("light" or "dark"), like FiliTheme.qml of the fili-shell
fn read_light() -> bool {
    std::fs::read_to_string(state_dir().join("theme")).is_ok_and(|t| t.trim() == "light")
}

fn read_accent() -> String {
    std::fs::read_to_string(state_dir().join("accent")).map_or_else(|_| "default".into(), |t| t.trim().to_string())
}

pub fn args() -> Vec<String> {
    std::env::args().skip(1).collect()
}

/// Waits for changes in a directory (inotify, blocked on read: nothing wakes up while nothing changes) and calls `then`
/// until it returns false.
fn watch_dir(dir: PathBuf, then: impl Fn() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        let Some(mut events) = crate::sys::inotify(&dir, libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_CREATE) else {
            return;
        };
        let mut buf = [0u8; 4096];
        while matches!(events.read(&mut buf), Ok(n) if n > 0) && then() {}
    });
}

#[derive(Default)]
pub struct FiliRust {
    light: bool,
    accent: QString,
    settings_rev: i32,
    key_nav: bool,
}

impl cxx_qt::Initialize for qobject::Fili {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().light = read_light();
        self.as_mut().rust_mut().accent = QString::from(&read_accent());
        // The settings directory (fili-update.toml, theme.toml written by `fili-theme font|header` or by hand)
        let qt = self.qt_thread();
        if let Some(dir) = theme::path().parent() {
            watch_dir(dir.to_path_buf(), move || {
                qt.queue(|mut f| {
                    let rev = f.settings_rev.wrapping_add(1);
                    f.as_mut().rust_mut().settings_rev = rev;
                    f.as_mut().theme_changed();
                })
                .is_ok()
            });
        }
        // The state directory (light or dark, accent)
        let qt = self.qt_thread();
        watch_dir(state_dir(), move || {
            let (light, accent) = (read_light(), read_accent());
            qt.queue(move |mut f| {
                if f.light != light || f.accent.to_string() != accent {
                    f.as_mut().rust_mut().light = light;
                    f.as_mut().rust_mut().accent = QString::from(&accent);
                    f.as_mut().theme_changed();
                }
            })
            .is_ok()
        });
        // Commands from `fili-update ctl`
        let qt = self.qt_thread();
        crate::ctl::serve(move |id, verb, arg| {
            let _ = qt.queue(move |mut f| f.as_mut().command(id, &QString::from(&verb), &QString::from(&arg)));
        });
    }
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[allow(clippy::unused_self)]
impl qobject::Fili {
    pub fn reply(&self, id: i32, answer: &QString) {
        crate::ctl::reply(id, &answer.to_string());
    }

    pub fn theme_json(&self) -> QString {
        QString::from(&theme::theme_json())
    }

    pub fn tr(&self, text: &QString) -> QString {
        QString::from(i18n::tr(&text.to_string()))
    }

    pub fn window_control(&self) -> bool {
        window::available()
    }

    pub fn window_state(&self) -> QString {
        QString::from(&window::state())
    }

    // Header of the window (toolbar): false = headless (settings and --no-header)
    pub fn header(&self) -> bool {
        theme::window_part("header", &args())
    }

    // Header and footer take the accent colour while the app needs the user (settings, --attention / --no-attention)
    pub fn attention(&self) -> bool {
        theme::window_part("attention", &args())
    }

    // Footer (status bar): false = hidden until it has something to say (settings and --no-footer)
    pub fn footer(&self) -> bool {
        theme::window_part("footer", &args())
    }

    pub fn window_buttons(&self) -> bool {
        ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), "window_buttons") != "0"
    }

    pub fn set_window_buttons(&self, on: bool) {
        ui_store("window_buttons", if on { "1" } else { "0" });
    }

    pub fn window_action(&self, name: &QString) -> bool {
        window::run(&name.to_string())
    }

    pub fn ui_state(&self, key: &QString) -> QString {
        QString::from(&ui_get(&std::fs::read_to_string(ui_file()).unwrap_or_default(), &key.to_string()))
    }

    pub fn set_ui_state(&self, key: &QString, value: &QString) {
        ui_store(&key.to_string(), &value.to_string());
    }

    pub fn about_rows(&self) -> QString {
        let version = option_env!("FILI_UPDATE_GIT").map(str::to_string).unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
        let rows = serde_json::json!([
            [i18n::tr("Also known as"), "fili-update"],
            [i18n::tr("Part of"), "Filigrane"],
            [i18n::tr("Version"), version],
            [i18n::tr("Packages from"), "xbps"],
        ]);
        QString::from(&rows.to_string())
    }

    pub fn package_app(&self, package: &QString) -> QString {
        let app = crate::desktop::app(std::path::Path::new("/usr/share"), &package.to_string(), &i18n::lang());
        let json = app.map(|a| serde_json::json!({ "name": a.name, "icon": a.icon.map(|i| format!("file://{}", i.display())) }));
        QString::from(&json.unwrap_or_default().to_string())
    }

    pub fn logs(&self, since: i32) -> QString {
        let (seq, entries) = crate::logs::since(u64::from(since.max(0).unsigned_abs()));
        QString::from(&serde_json::json!({ "seq": seq, "entries": entries }).to_string())
    }

    pub fn log_file(&self) -> QString {
        QString::from(&crate::logs::path().display().to_string())
    }

    pub fn clear_logs(&self) {
        crate::logs::clear();
    }

    pub fn open_path(&self, path: &QString) {
        let _ = std::process::Command::new("xdg-open")
            .arg(path.to_string())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }

    pub fn ask_lia(&self) {
        let child = std::process::Command::new("fili-ai")
            .arg("here")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn lia_available(&self) -> bool {
        std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("fili-ai-daemon").is_file()))
    }

    pub fn report_problem(&self, text: &QString) -> QString {
        let said = text.to_string();
        let message = if said.trim().is_empty() { "Problem reported from the Debug panel".to_string() } else { said };
        QString::from(&crate::logs::incident("manual", &message, true).unwrap_or_default())
    }

    pub fn copy_text(&self, text: &QString) {
        use std::io::Write;
        if let Ok(mut c) = std::process::Command::new("wl-copy")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            && let Some(mut stdin) = c.stdin.take()
        {
            let _ = stdin.write_all(text.to_string().as_bytes());
        }
    }
}

/// Lines of the installation kept for the window
const OUTPUT_LINES: usize = 500;

/// This program, even after the update replaced its file
fn itself(args: &[&str]) -> Command {
    let mut command = Command::new("/proc/self/exe");
    command.args(args);
    command
}

/// `@progress install 625 0 2` -> ("install", 0.625, 0.0, 2.0)
fn step(line: &str) -> Option<(String, f64, f64, f64)> {
    let mut words = line.strip_prefix("@progress ")?.split(' ');
    let phase = words.next()?.to_string();
    let mut number = || words.next()?.parse::<f64>().ok();
    Some((phase, number()? / 1000.0, number()?, number()?))
}

fn answer(args: &[&str]) -> Option<String> {
    // `check` fails when one source could not be read, and still answers
    let out = itself(args).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    text.starts_with('{').then_some(text)
}

/// The usual failures of `apply`, in the language of the window; the others stay as the program wrote them
fn translated(problem: &str) -> String {
    match problem {
        "Authentication refused: nothing was changed" => i18n::tr("Authentication refused: nothing was changed"),
        "Not enough free space on /: nothing was changed" => i18n::tr("Not enough free space on /: nothing was changed"),
        other => other,
    }
    .to_string()
}

pub struct UpdatesRust {
    report: QString,
    status: QString,
    checking: bool,
    installing: bool,
    phase: QString,
    fraction: f64,
    done: f64,
    total: f64,
    output: QString,
    problem: QString,
    channel: QString,
    automatic: QString,
    configuring: bool,
}

impl Default for UpdatesRust {
    fn default() -> Self {
        Self {
            report: QString::from("null"),
            status: QString::from("null"),
            checking: false,
            installing: false,
            phase: QString::default(),
            fraction: 0.0,
            done: 0.0,
            total: 0.0,
            output: QString::default(),
            problem: QString::default(),
            channel: QString::from("null"),
            automatic: QString::from("null"),
            configuring: false,
        }
    }
}

/// The last line a command wrote on standard error, its reason for not doing what was asked
fn failure(out: &std::process::Output) -> Option<String> {
    if out.status.success() {
        return None;
    }
    let err = String::from_utf8_lossy(&out.stderr);
    let line = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("");
    Some(line.split_once(": ").map_or(line, |(_, why)| why).to_owned())
}

impl cxx_qt::Initialize for qobject::Updates {
    fn initialize(mut self: Pin<&mut Self>) {
        if let Some(status) = answer(&["status", "--json"]) {
            self.as_mut().rust_mut().status = QString::from(&status);
        }
        if let Some(channel) = answer(&["channel", "get", "--json"]) {
            self.as_mut().rust_mut().channel = QString::from(&channel);
        }
        if let Some(automatic) = answer(&["auto", "status", "--json"]) {
            self.as_mut().rust_mut().automatic = QString::from(&automatic);
        }
    }
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[allow(clippy::unused_self)]
impl qobject::Updates {
    pub fn check(mut self: Pin<&mut Self>) {
        if self.checking || self.installing {
            return;
        }
        self.as_mut().rust_mut().checking = true;
        self.as_mut().changed();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let report = answer(&["check", "--refresh", "--json"]);
            let status = answer(&["status", "--json"]);
            let _ = qt.queue(move |mut u| {
                let mut state = u.as_mut().rust_mut();
                state.checking = false;
                match report {
                    Some(report) => state.report = QString::from(&report),
                    None => state.problem = QString::from(i18n::tr("The updates could not be read")),
                }
                if let Some(status) = status {
                    state.status = QString::from(&status);
                }
                u.changed();
            });
        });
    }

    pub fn install(mut self: Pin<&mut Self>) {
        if self.checking || self.installing {
            return;
        }
        {
            let mut state = self.as_mut().rust_mut();
            state.installing = true;
            state.phase = QString::default();
            (state.fraction, state.done, state.total) = (0.0, 0.0, 0.0);
            state.output = QString::default();
            state.problem = QString::default();
        }
        self.as_mut().changed();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            // One pipe for both outputs: the lines stay in the order they were written
            let child = std::io::pipe().and_then(|(reader, writer)| {
                let mut command = itself(&["apply", "--yes", "--progress"]);
                command.stdin(std::process::Stdio::null()).stdout(writer.try_clone()?).stderr(writer);
                Ok((command.spawn()?, reader))
            });
            let mut lines: Vec<String> = Vec::new();
            let ok = match child {
                Ok((mut child, reader)) => {
                    // `command` is gone: the only writers left are the child and its own children
                    for line in std::io::BufReader::new(reader).split(b'\n').map_while(Result::ok) {
                        let line = String::from_utf8_lossy(&line).into_owned();
                        if let Some((phase, fraction, done, total)) = step(&line) {
                            let _ = qt.queue(move |mut u| {
                                let mut state = u.as_mut().rust_mut();
                                state.phase = QString::from(&phase);
                                (state.fraction, state.done, state.total) = (fraction, done, total);
                                u.changed();
                            });
                            continue;
                        }
                        lines.push(line);
                        if lines.len() > OUTPUT_LINES {
                            lines.remove(0);
                        }
                        let text = lines.join("\n");
                        let _ = qt.queue(move |mut u| {
                            u.as_mut().rust_mut().output = QString::from(&text);
                            u.changed();
                        });
                    }
                    child.wait().is_ok_and(|s| s.success())
                }
                Err(e) => {
                    lines.push(e.to_string());
                    false
                }
            };
            // The last line says what went wrong
            let problem =
                if ok { String::new() } else { lines.iter().rev().find(|l| !l.is_empty()).cloned().unwrap_or_default() };
            if !ok {
                log::warn!("installation not complete: {problem}");
            }
            let _ = qt.queue(move |mut u| {
                let mut state = u.as_mut().rust_mut();
                state.installing = false;
                state.problem = QString::from(&translated(&problem));
                u.as_mut().changed();
                u.as_mut().finished(ok);
                u.check();
            });
        });
    }

    pub fn publish_context(&self, state: &QString) {
        context::publish(&state.to_string());
    }

    pub fn set_channel(self: Pin<&mut Self>, name: &QString) {
        self.configure(vec!["channel".into(), "set".into(), name.to_string()]);
    }

    pub fn set_automatic(self: Pin<&mut Self>, on: bool) {
        self.configure(vec!["auto".into(), if on { "on" } else { "off" }.into()]);
    }

    pub fn set_automatic_option(self: Pin<&mut Self>, key: &QString, value: &QString) {
        self.configure(vec!["auto".into(), "set".into(), key.to_string(), value.to_string()]);
    }

    /// Runs one command that changes a setting, out of the interface thread (it can wait for a password), then reads
    /// the settings again. A channel brings other updates: they are checked again too.
    fn configure(mut self: Pin<&mut Self>, args: Vec<String>) {
        if self.configuring || self.installing {
            return;
        }
        {
            let mut state = self.as_mut().rust_mut();
            state.configuring = true;
            state.problem = QString::default();
        }
        self.as_mut().changed();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let words: Vec<&str> = args.iter().map(String::as_str).collect();
            let problem = match itself(&words).stdin(std::process::Stdio::null()).output() {
                Ok(out) => failure(&out),
                Err(e) => Some(e.to_string()),
            };
            let channel = answer(&["channel", "get", "--json"]);
            let automatic = answer(&["auto", "status", "--json"]);
            let recheck = words[0] == "channel" && problem.is_none();
            let _ = qt.queue(move |mut u| {
                let mut state = u.as_mut().rust_mut();
                state.configuring = false;
                if let Some(why) = problem {
                    log::warn!("setting not changed: {why}");
                    state.problem = QString::from(&why);
                }
                if let Some(channel) = channel {
                    state.channel = QString::from(&channel);
                }
                if let Some(automatic) = automatic {
                    state.automatic = QString::from(&automatic);
                }
                u.as_mut().changed();
                if recheck {
                    u.check();
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_progress_of_an_installation() {
        assert_eq!(super::step("@progress install 625 0 2"), Some(("install".to_string(), 0.625, 0.0, 2.0)));
        assert_eq!(super::step("[1/2] foo-1_1: updated successfully."), None);
    }
}
