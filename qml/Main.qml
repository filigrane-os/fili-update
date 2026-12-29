// Window of Arrivage (fili-update): the pending updates of this machine, by source, and one button that installs them all.
// Header (Update All, title, refresh, window buttons), a band while the updates are installed and when something is left to do
// (restart), the list (applications by name and icon, then the rest), the output of the installation (foldable), a footer: the anatomy of every fili-* window (app-window.md of the filigrane-ui skill).
// The window changes nothing itself: it runs `fili-update check` and `apply` and shows what they say (src/bridge.rs).
// Shortcuts: Ctrl+R check, Ctrl+Return update all, Up / Down line, Return release notes, Ctrl+C copy the name,
// Ctrl+L details, Ctrl+, settings (channel, automatic updates), Ctrl+W close.
import QtQuick
import QtQuick.Controls.Basic
import Fili.Update
import Fili.UI

ApplicationWindow {
    id: win
    // The kit reads the theme through the application's object. Evaluated first: the tokens must be right from the first binding
    readonly property bool kitReady: { FiliHost.backend = Fili; return true; }
    FontLoader { source: "qrc:/qt/qml/Fili/Update/fonts/Jost-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Update/fonts/JetBrainsMono-Variable.ttf" }
    FontLoader { source: "qrc:/qt/qml/Fili/Update/fonts/FiliIcons.ttf" }
    width: 760
    height: 560
    minimumWidth: 520
    minimumHeight: 360
    visible: true
    color: FiliTheme.background
    title: "Arrivage"

    Updates { id: up }

    // ---- State ---------------------------------------------------------------------------------------------------
    readonly property var report: JSON.parse(up.report)
    readonly property var status: JSON.parse(up.status)
    readonly property int count: report ? report.count : 0
    readonly property var rows: listRows(report)
    // Index in `rows` of the update the user points at, -1 for none
    property int selected: -1
    readonly property var current: selected >= 0 && selected < rows.length && rows[selected].kind === "item" ? rows[selected] : null
    property bool detailsOpen: false
    property bool showHeader: Fili.header()
    property bool showFooter: Fili.footer()
    property bool windowButtons: Fili.windowButtons()
    // The app waits for the user (attentionText says why): header and footer take the accent colour when the setting is on
    property bool attentionOn: Fili.attention()
    property string attentionText: ""
    readonly property bool attending: attentionOn && attentionText !== ""
    readonly property color onAccent: (0.299 * FiliTheme.accentColor.r + 0.587 * FiliTheme.accentColor.g + 0.114 * FiliTheme.accentColor.b) > 0.55 ? "#14181f" : "#ffffff"
    readonly property color tintHover: FiliTheme.alpha(onAccent, 0.2)
    readonly property bool modal: confirm.visible || about.visible || prefs.visible
    readonly property bool footerShown: showFooter || up.installing || up.problem !== "" || attending
    // What is left to the user after an installation: a restart, or the command that finishes the update of Filigrane
    readonly property string finishCommand: { const m = /To finish, run: (.+)/.exec(up.output); return m ? m[1] : ""; }
    readonly property bool restartNeeded: status !== null && status.restart === true

    function sourceTitle(id) {
        return id === "packages" ? Fili.tr("Packages") : id === "restricted" ? Fili.tr("Restricted packages")
             : id === "distribution" ? "Filigrane" : id === "agents" ? Fili.tr("AI agents") : id;
    }
    function size(bytes) {
        const n = Math.abs(bytes), sign = bytes < 0 ? "−" : "";
        const f = (v, d) => sign + Number(v).toLocaleString(Qt.locale(), "f", d);
        return n >= 1e9 ? f(n / 1e9, 1) + " " + Fili.tr("GB") : n >= 1e6 ? f(n / 1e6, 1) + " " + Fili.tr("MB") : n >= 1e3 ? f(n / 1e3, 0) + " " + Fili.tr("kB") : f(n, 0) + " " + Fili.tr("B");
    }
    // Without the revision of the package: "0.15.0_18" is 0.15.0
    function bare(version) { return version.replace(/_\d+$/, ""); }
    // "6.10.2_1" and "6.10.2_2" only differ by their revision: it stays
    function versions(old, next) {
        return bare(old) !== bare(next) ? [bare(old), bare(next)] : [old, next];
    }
    function itemRow(source, i, app) {
        const commit = source === "distribution";
        let from = "", to = i.new || "", state = "";
        if (i.action === "remove") {
            from = bare(i.current || "");
            state = Fili.tr("Removed");
        } else if (i.action === "install" && !commit) {
            to = bare(to);
            state = Fili.tr("New");
        } else if (!commit && i.current) {
            [from, to] = versions(i.current, to);
        }
        if (i.action === "hold")
            state = Fili.tr("Held");
        else if (i.reboot)
            state = Fili.tr("Restart");
        return { kind: "item", source: source, name: i.name, label: app ? app.name : i.name, icon: app && app.icon ? app.icon : "", commit: commit,
                 from: from, to: to, state: state, version: [from, to].filter(v => v !== "").join(" → "),
                 bytes: i.download || 0, download: i.download && i.action !== "hold" ? size(i.download) : "", homepage: i.homepage || "", held: i.action === "hold" };
    }
    function listRows(r) {
        const out = [];
        const section = (title, items) => {
            if (items.length === 0)
                return;
            const bytes = items.reduce((sum, i) => sum + (i.download !== "" ? i.bytes : 0), 0);
            out.push({ kind: "section", title: title, count: items.filter(i => !i.held).length, download: bytes > 0 ? size(bytes) : "" });
            out.push(...items);
        };
        for (const s of r ? r.sources : []) {
            if (s.items.length === 0 && !s.error)
                continue;
            const items = s.items.map(i => itemRow(s.id, i, s.id === "distribution" ? null : JSON.parse(Fili.packageApp(i.name))));
            // What the user knows by name comes before the libraries and the kernel
            if (s.id === "packages" && items.some(i => i.icon !== "")) {
                section(Fili.tr("Applications"), items.filter(i => i.icon !== ""));
                section(Fili.tr("System"), items.filter(i => i.icon === ""));
            } else if (items.length > 0) {
                section(sourceTitle(s.id), items);
            } else {
                out.push({ kind: "section", title: sourceTitle(s.id), count: 0, download: "" });
            }
            if (s.blocked)
                out.push({ kind: "note", text: Fili.tr("Not installed from here: %1").replace("%1", s.blocked), error: false });
            if (s.error)
                out.push({ kind: "note", text: s.error, error: true });
        }
        return out;
    }
    function summary() {
        if (!report)
            return Fili.tr("Checking for updates…");
        if (count === 0)
            return report.sources.some(s => s.error) ? Fili.tr("Some updates could not be checked") : Fili.tr("Up to date");
        const n = count === 1 ? Fili.tr("1 update") : Fili.tr("%1 updates").replace("%1", count);
        return report.download > 0 ? n + " · " + Fili.tr("%1 to download").replace("%1", size(report.download)) : n;
    }
    function progressText() {
        if (up.phase === "download")
            return Fili.tr("Downloading: %1 of %2").replace("%1", size(up.done)).replace("%2", size(up.total));
        if (up.phase === "install")
            return Fili.tr("Installing: %1 of %2").replace("%1", up.done).replace("%2", up.total);
        return up.phase === "other" ? Fili.tr("Finishing…") : Fili.tr("Installing…");
    }
    function lastUpdate() {
        const last = status ? status.last : null;
        if (!last)
            return "";
        const days = Math.max(0, Math.floor((Date.now() / 1000 - last.when) / 86400));
        let text = days === 0 ? Fili.tr("Last update today") : days === 1 ? Fili.tr("Last update yesterday") : Fili.tr("Last update %1 days ago").replace("%1", days);
        if (last.snapshot !== null)
            text += " · " + Fili.tr("snapshot %1 taken before it").replace("%1", last.snapshot);
        return text;
    }
    function step(n) {
        for (let i = selected < 0 ? (n > 0 ? 0 : rows.length - 1) : selected + n; i >= 0 && i < rows.length; i += n) {
            if (rows[i].kind === "item") {
                selected = i;
                list.positionViewAtIndex(i, ListView.Contain);
                return;
            }
        }
    }
    function askUpdate() { confirm.open(); }
    function openNotes() { if (current && current.homepage !== "") Fili.openPath(current.homepage); }
    // An installation is never interrupted: closing waits for it
    function quit() { if (up.installing) refused.restart(); else Qt.quit(); }
    function attend(text) { attentionText = text || Fili.tr("Needs your attention"); alert(0); }
    function showTip(owner, text) { tooltip.show(owner, { text: text }); }
    function hideTip(owner) { tooltip.hide(owner); }
    function publishContext() {
        const pick = r => ({ source: r.source, name: r.name, version: r.version });
        up.publishContext(JSON.stringify({ updates: rows.filter(r => r.kind === "item").map(pick), count: count, selected: current ? pick(current) : null, installing: up.installing, problem: up.problem }));
    }

    Timer { id: refused; interval: 4000 }
    onClosing: close => { if (up.installing) { close.accepted = false; refused.restart(); } }
    onActiveChanged: if (active) attentionText = ""
    onRowsChanged: { selected = -1; Qt.callLater(publishContext); }
    onSelectedChanged: Qt.callLater(publishContext)
    Component.onCompleted: up.check()
    Connections {
        target: up
        function onFinished(ok) {
            if (!ok)
                win.detailsOpen = true;
            if (!win.active)
                win.attend(ok ? Fili.tr("The updates are installed") : up.problem);
        }
    }
    // `fili-update --shot FILE [MILLISECONDS]`: draws the window into a PNG and quits (documentation, tests without a screen)
    Timer {
        readonly property var args: Qt.application.arguments
        readonly property int at: args.indexOf("--shot")
        interval: at >= 0 && at + 2 < args.length && Number(args[at + 2]) > 0 ? Number(args[at + 2]) : 2500
        running: at >= 0 && at + 1 < args.length
        onTriggered: scene.grabToImage(r => { r.saveToFile(args[at + 1]); Qt.exit(0); })
    }
    Connections {
        target: Fili
        function onThemeChanged() {
            win.showHeader = Fili.header();
            win.showFooter = Fili.footer();
            win.attentionOn = Fili.attention();
        }
    }

    // ---- Commands: the menu of the fili-bar and the assistant (fili-update ctl) ----------------------------------------
    readonly property var actions: ({
        "about": { on: () => true, run: () => about.show() },
        "settings": { on: () => true, run: () => prefs.open("") },
        "channel": { on: () => true, run: () => prefs.open("channel") },
        "automatic-updates": { on: () => true, run: () => prefs.open("automatic") },
        "refresh": { on: () => !up.checking && !up.installing, run: () => up.check() },
        "update": { on: () => !win.modal && !up.checking && !up.installing && win.count > 0, run: () => win.askUpdate() },
        "next": { on: () => !win.modal, run: () => win.step(1) },
        "previous": { on: () => !win.modal, run: () => win.step(-1) },
        "release-notes": { on: () => !win.modal && win.current !== null && win.current.homepage !== "", run: () => win.openNotes() },
        "copy-name": { on: () => win.current !== null, run: () => Fili.copyText(win.current.name) },
        "toggle-details": { on: () => true, run: () => win.detailsOpen = !win.detailsOpen },
        "toggle-header": { on: () => true, run: () => win.showHeader = !win.showHeader },
        "toggle-footer": { on: () => true, run: () => win.showFooter = !win.showFooter },
        "attention": { on: () => true, run: () => win.attend("") },
        "attention-clear": { on: () => win.attentionText !== "", run: () => win.attentionText = "" },
        "debug": { on: () => true, run: () => debug.open = !debug.open },
        "toggle-window-buttons": { on: () => true, run: () => { win.windowButtons = !win.windowButtons; Fili.setWindowButtons(win.windowButtons); } },
        "window-actions": { on: () => win.windowButtons, run: () => windowPanel.visible ? windowPanel.close() : windowPanel.open() },
        "close": { on: () => true, run: () => win.quit() }
    })
    function runAction(name) {
        const a = actions[name];
        if (!a)
            return { ok: false, error: "unknown action: " + name + " (fili-update ctl actions lists them)" };
        if (!a.on())
            return { ok: false, error: "action disabled now: " + name };
        a.run();
        return { ok: true };
    }
    Connections {
        target: Fili
        function onCommand(id, verb, arg) {
            let answer;
            if (verb === "action")
                answer = win.runAction(arg.split(" ")[0]);
            else if (verb === "actions")
                answer = { ok: true, actions: Object.keys(win.actions).map(n => ({ name: n, enabled: win.actions[n].on() })) };
            else if (verb === "state")
                answer = { ok: true, count: win.count, checking: up.checking, installing: up.installing, problem: up.problem, confirming: confirm.visible, restart: win.status ? win.status.restart : false };
            else
                answer = { ok: false, error: "unknown command: " + verb };
            Fili.reply(id, JSON.stringify(answer));
        }
    }

    // ---- Shortcuts -----------------------------------------------------------------------------------------------
    Shortcut { sequence: "Ctrl+,"; onActivated: win.runAction("settings") }
    Shortcut { sequence: "Ctrl+W"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.quit() }
    Shortcut { sequence: "Ctrl+R"; onActivated: win.runAction("refresh") }
    Shortcut { sequence: "F5"; onActivated: win.runAction("refresh") }
    Shortcut { sequence: "Ctrl+Return"; onActivated: win.runAction("update") }
    Shortcut { sequence: "Down"; enabled: !win.modal; onActivated: win.runAction("next") }
    Shortcut { sequence: "Up"; enabled: !win.modal; onActivated: win.runAction("previous") }
    Shortcut { sequence: "Return"; enabled: !win.modal; onActivated: win.runAction("release-notes") }
    Shortcut { sequence: "Ctrl+C"; enabled: !win.modal && win.current !== null; onActivated: win.runAction("copy-name") }
    Shortcut { sequence: "Ctrl+L"; onActivated: win.runAction("toggle-details") }
    Shortcut { sequence: "Ctrl+Shift+L"; onActivated: win.runAction("debug") }
    Shortcut { sequence: "Ctrl+Shift+W"; enabled: win.windowButtons; onActivated: win.runAction("window-actions") }

    component BandText: Text {
        elide: Text.ElideRight
        textFormat: Text.PlainText
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.size
        color: FiliTheme.text
    }
    // One thing left to do: an icon, a sentence, the command under it; a button sits at the right of the line
    component BandLine: Item {
        id: line
        property string icon
        property string text
        property string detail
        readonly property real buttonWidth: children.length > 2 ? children[2].width + FiliTheme.space4 : 0
        width: parent.width
        height: Math.max(lineTexts.height, FiliTheme.sideRowHeight)
        FiliIcon { anchors.verticalCenter: parent.verticalCenter; name: line.icon; size: FiliTheme.iconSize; color: FiliTheme.warning }
        Column {
            id: lineTexts
            anchors { left: parent.left; leftMargin: FiliTheme.iconSize + FiliTheme.space3; right: parent.right; rightMargin: line.buttonWidth; verticalCenter: parent.verticalCenter }
            BandText { width: parent.width; wrapMode: Text.Wrap; text: line.text }
            BandText { width: parent.width; visible: line.detail !== ""; elide: Text.ElideMiddle; text: line.detail; font.family: FiliTheme.mono; font.pixelSize: FiliTheme.sizeSmall; color: FiliTheme.textSecondary }
        }
    }
    component Cell: Text {
        anchors.verticalCenter: parent.verticalCenter
        elide: Text.ElideRight
        textFormat: Text.PlainText
        font.family: FiliTheme.mono
        font.pixelSize: FiliTheme.sizeSmall
        color: FiliTheme.textSecondary
    }

    // Everything that is drawn sits in one item, so that a picture of the window can be taken (--shot)
    Item {
        id: scene
        anchors.fill: parent
        Rectangle { anchors.fill: parent; color: FiliTheme.background; z: -1 }

        // ---- Header ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: toolbar
            FiliWindowDecor {}
            width: parent.width
            height: win.showHeader ? FiliTheme.toolbarHeight : 0
            visible: win.showHeader
            color: win.attending ? FiliTheme.accentColor : FiliTheme.background
            MouseArea { anchors.fill: parent; z: -1; enabled: win.attending; onClicked: win.attentionText = "" }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            FiliButton {
                id: updateButton
                visible: win.count > 0 || up.installing
                anchors { left: parent.left; leftMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                filled: true
                iconName: "download"
                label: up.installing ? Fili.tr("Installing…") : Fili.tr("Update All")
                enabledState: !up.installing && !up.checking
                onClicked: win.runAction("update")
            }
            Column {
                anchors { left: updateButton.visible ? updateButton.right : parent.left; leftMargin: updateButton.visible ? FiliTheme.space3 : FiliTheme.margin; right: refreshButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                Text {
                    width: parent.width
                    elide: Text.ElideRight
                    text: "Arrivage"
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeList
                    font.weight: FiliTheme.weightAccent
                    color: win.attending ? win.onAccent : FiliTheme.text
                }
                Text {
                    width: parent.width
                    elide: Text.ElideRight
                    text: win.summary()
                    font.family: FiliTheme.mono
                    font.pixelSize: FiliTheme.sizeSmall
                    color: win.attending ? win.onAccent : FiliTheme.textSecondary
                }
            }
            Rectangle {
                id: closeButton
                visible: win.windowButtons
                anchors { right: parent.right; rightMargin: (toolbar.height - height) / 2; verticalCenter: parent.verticalCenter }
                width: 28
                height: 24
                radius: FiliTheme.radiusControl
                color: closeArea.pressed ? FiliTheme.danger : closeArea.containsMouse ? FiliTheme.alpha(FiliTheme.danger, 0.75) : "transparent"
                WindowGlyph { anchors.centerIn: parent; kind: "close"; width: 16; height: 16; color: closeArea.containsMouse ? "#ffffff" : win.attending ? win.onAccent : FiliTheme.text }
                MouseArea { id: closeArea; anchors.fill: parent; hoverEnabled: true; onClicked: win.quit() }
                Accessible.role: Accessible.Button
                Accessible.name: Fili.tr("Close window")
            }
            FiliWindowButton {
                id: windowButton
                visible: win.windowButtons
                panel: windowPanel
                anchors { right: closeButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
                hoverColor: win.attending ? win.tintHover : FiliTheme.hoverFill
            }
            FiliLiaButton {
                id: liaButton
                visible: Fili.liaAvailable()
                anchors { right: windowButton.visible ? windowButton.left : parent.right; rightMargin: windowButton.visible ? FiliTheme.space1 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                ink: win.attending ? win.onAccent : FiliTheme.text
            }
            FiliIconButton {
                id: settingsButton
                anchors { right: liaButton.visible ? liaButton.left : windowButton.visible ? windowButton.left : parent.right; rightMargin: liaButton.visible || windowButton.visible ? FiliTheme.space3 : FiliTheme.margin; verticalCenter: parent.verticalCenter }
                name: "settings"
                tip: Fili.tr("Settings")
                hint: "Ctrl+,"
                ink: win.attending ? win.onAccent : FiliTheme.text
                onClicked: win.runAction("settings")
            }
            FiliIconButton {
                id: refreshButton
                anchors { right: settingsButton.left; rightMargin: FiliTheme.space1; verticalCenter: parent.verticalCenter }
                name: "refresh"
                tip: Fili.tr("Check for updates")
                hint: "Ctrl+R"
                ink: win.attending ? win.onAccent : FiliTheme.text
                onClicked: win.runAction("refresh")
            }
        }

        // ---- The installation, then what is left to do ----------------------------------------------------------------
        Rectangle {
            id: band
            anchors.top: toolbar.bottom
            width: parent.width
            visible: up.installing || win.restartNeeded || win.finishCommand !== ""
            height: visible ? bandLines.height + 2 * FiliTheme.space3 : 0
            color: FiliTheme.surface
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            Column {
                id: bandLines
                anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                spacing: FiliTheme.space3
                Column {
                    id: progress
                    readonly property bool unknown: up.phase === "" || up.phase === "other"
                    visible: up.installing
                    width: parent.width
                    spacing: FiliTheme.space2
                    Item {
                        width: parent.width
                        height: progressLabel.height
                        BandText {
                            id: progressLabel
                            anchors { left: parent.left; right: percent.left; rightMargin: FiliTheme.space3 }
                            text: win.progressText()
                        }
                        Text {
                            id: percent
                            anchors { right: parent.right; baseline: progressLabel.baseline }
                            text: progress.unknown ? "" : Math.floor(up.fraction * 100) + " %"
                            font.family: FiliTheme.mono
                            font.pixelSize: FiliTheme.sizeSmall
                            color: FiliTheme.textSecondary
                        }
                    }
                    // Two bars: the one of the kit keeps the offset of its animation once it has been indeterminate
                    FiliProgressBar { visible: !progress.unknown; width: parent.width; value: up.fraction }
                    FiliProgressBar { visible: progress.unknown; width: parent.width; indeterminate: true }
                }
                BandLine {
                    visible: !up.installing && win.restartNeeded
                    icon: "reset"
                    text: Fili.tr("Restart the computer to finish the update.")
                }
                BandLine {
                    visible: !up.installing && win.finishCommand !== ""
                    icon: "terminal"
                    text: Fili.tr("One command to run in a terminal finishes the update of Filigrane:")
                    detail: win.finishCommand
                    FiliButton {
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        iconName: copied.running ? "check" : "copy"
                        label: copied.running ? Fili.tr("Copied") : Fili.tr("Copy Command")
                        primary: true
                        onClicked: { Fili.copyText(win.finishCommand); copied.restart(); }
                    }
                }
            }
            Timer { id: copied; interval: 2000 }
        }

        // ---- The updates ----------------------------------------------------------------------------------------------
        ListView {
            id: list
            anchors { top: band.bottom; bottom: details.top; left: parent.left; right: parent.right }
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            model: win.rows
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                readonly property string kind: modelData.kind
                width: list.width
                height: kind === "section" ? FiliTheme.sideRowHeight + FiliTheme.space4 : kind === "note" ? note.implicitHeight + FiliTheme.space2 : FiliTheme.sideRowHeight
                Accessible.role: kind === "item" ? Accessible.ListItem : Accessible.StaticText
                Accessible.name: kind === "item" ? [modelData.label, modelData.version, modelData.state].join(" ") : kind === "section" ? modelData.title : modelData.text

                Text {
                    id: sectionTitle
                    visible: row.kind === "section"
                    anchors { left: parent.left; leftMargin: FiliTheme.margin; right: sectionSize.left; rightMargin: FiliTheme.space3; bottom: parent.bottom; bottomMargin: FiliTheme.space1 }
                    elide: Text.ElideRight
                    text: row.kind !== "section" ? "" : row.modelData.title.toUpperCase() + (row.modelData.count > 0 ? "  " + row.modelData.count : "")
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeLabel
                    font.weight: FiliTheme.weightAccent
                    font.letterSpacing: 1.4
                    color: FiliTheme.muted
                }
                Text {
                    id: sectionSize
                    visible: row.kind === "section"
                    anchors { right: parent.right; rightMargin: FiliTheme.margin; baseline: sectionTitle.baseline }
                    text: row.kind === "section" ? row.modelData.download : ""
                    font.family: FiliTheme.mono
                    font.pixelSize: FiliTheme.sizeLabel
                    color: FiliTheme.muted
                }
                Text {
                    id: note
                    visible: row.kind === "note"
                    anchors { left: parent.left; leftMargin: FiliTheme.margin; right: parent.right; rightMargin: FiliTheme.margin; verticalCenter: parent.verticalCenter }
                    wrapMode: Text.Wrap
                    text: row.kind === "note" ? row.modelData.text : ""
                    font.family: FiliTheme.font
                    font.pixelSize: FiliTheme.sizeSmall
                    color: row.kind === "note" && row.modelData.error ? FiliTheme.danger : FiliTheme.warning
                }
                Rectangle {
                    visible: row.kind === "item"
                    anchors { fill: parent; leftMargin: FiliTheme.space3; rightMargin: FiliTheme.space3 }
                    radius: FiliTheme.radiusControl
                    color: row.index === win.selected ? FiliTheme.selection : area.containsMouse ? FiliTheme.hoverFill : "transparent"
                }
                Item {
                    id: cells
                    readonly property var item: row.kind === "item" ? row.modelData : null
                    readonly property bool commit: item !== null && item.commit
                    // The versions start at the same place in every section
                    readonly property real versionX: Math.round(width * 0.42)
                    visible: item !== null
                    anchors { fill: parent; leftMargin: FiliTheme.margin; rightMargin: FiliTheme.margin }
                    Image {
                        id: icon
                        visible: cells.item !== null && cells.item.icon !== ""
                        anchors.verticalCenter: parent.verticalCenter
                        width: visible ? 20 : 0
                        height: 20
                        sourceSize: Qt.size(40, 40)
                        fillMode: Image.PreserveAspectFit
                        smooth: true
                        asynchronous: true
                        source: visible ? cells.item.icon : ""
                    }
                    Text {
                        id: nameText
                        // A commit of Filigrane is a sentence: it takes the room, its hash needs little
                        anchors { left: icon.right; leftMargin: icon.visible ? FiliTheme.space2 : 0; verticalCenter: parent.verticalCenter }
                        width: (cells.commit ? parent.width - sizeText.width : cells.versionX) - x - FiliTheme.space3
                        elide: Text.ElideRight
                        textFormat: Text.PlainText
                        text: cells.item ? cells.item.label : ""
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.size
                        color: FiliTheme.text
                    }
                    // What it was, faint, then what it becomes; without the room for both, only the second
                    Cell {
                        id: fromText
                        x: cells.versionX
                        width: implicitWidth + toText.implicitWidth <= stateText.x - toText.anchors.rightMargin - cells.versionX ? implicitWidth : 0
                        visible: width > 0
                        text: !cells.item || cells.commit || cells.item.from === "" ? "" : cells.item.from + (cells.item.to !== "" ? " → " : "")
                    }
                    Cell {
                        id: toText
                        anchors { left: fromText.right; right: stateText.left; rightMargin: stateText.text !== "" ? FiliTheme.space3 : 0 }
                        text: cells.item && !cells.commit ? cells.item.to : ""
                        color: FiliTheme.text
                    }
                    Text {
                        id: stateText
                        anchors { right: sizeText.left; verticalCenter: parent.verticalCenter }
                        text: cells.item ? cells.item.state : ""
                        font.family: FiliTheme.font
                        font.pixelSize: FiliTheme.sizeSmall
                        color: FiliTheme.textSecondary
                    }
                    Cell {
                        id: sizeText
                        anchors.right: parent.right
                        width: 80
                        horizontalAlignment: Text.AlignRight
                        text: !cells.item ? "" : cells.commit ? cells.item.to : cells.item.download
                        color: FiliTheme.muted
                    }
                }
                MouseArea {
                    id: area
                    anchors.fill: parent
                    enabled: row.kind === "item"
                    hoverEnabled: true
                    onClicked: win.selected = row.index
                    onDoubleClicked: win.openNotes()
                }
            }
            KineticScroll {}
        }
        FiliScrollBar { flick: list; anchors { top: list.top; bottom: list.bottom; right: list.right } }
        FiliEmptyState {
            anchors.fill: list
            visible: win.rows.length === 0
            text: !win.report ? Fili.tr("Checking for updates…") : Fili.tr("This computer is up to date")
        }

        // ---- Output of the installation -------------------------------------------------------------------------------
        Rectangle {
            id: details
            anchors { bottom: debug.top; left: parent.left; right: parent.right }
            height: win.detailsOpen ? Math.min(220, win.height / 2) : 0
            visible: win.detailsOpen
            color: FiliTheme.backgroundDeep
            Rectangle { width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            Flickable {
                id: outputView
                anchors { fill: parent; margins: FiliTheme.space3; leftMargin: FiliTheme.margin }
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                contentWidth: width
                contentHeight: outputText.height
                // The last lines are the ones that matter
                onContentHeightChanged: contentY = Math.max(0, contentHeight - height)
                TextEdit {
                    id: outputText
                    width: outputView.width
                    readOnly: true
                    selectByMouse: true
                    wrapMode: TextEdit.WrapAnywhere
                    textFormat: TextEdit.PlainText
                    text: up.output !== "" ? up.output : Fili.tr("Nothing installed since this window was opened.")
                    font.family: FiliTheme.mono
                    font.pixelSize: FiliTheme.sizeSmall
                    color: FiliTheme.textSecondary
                    selectionColor: FiliTheme.selection
                    selectedTextColor: FiliTheme.text
                }
                KineticScroll {}
            }
            FiliScrollBar { flick: outputView; anchors { top: outputView.top; bottom: outputView.bottom; right: parent.right } }
        }

        FiliDebugPanel {
            id: debug
            anchors { bottom: statusbar.top; left: parent.left; right: parent.right }
        }

        // ---- Footer ---------------------------------------------------------------------------------------------------
        Rectangle {
            id: statusbar
            anchors.bottom: parent.bottom
            width: parent.width
            height: win.footerShown ? FiliTheme.statusHeight : 0
            visible: win.footerShown
            color: win.attending ? FiliTheme.accentColor : FiliTheme.backgroundDeep
            Rectangle { width: parent.width; height: FiliTheme.borderWidth; color: FiliTheme.divider }
            MouseArea { anchors.fill: parent; enabled: win.attending; onClicked: win.attentionText = "" }
            Text {
                anchors { left: parent.left; leftMargin: FiliTheme.margin; right: progressBar.visible ? progressBar.left : detailsButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                elide: Text.ElideRight
                text: win.attending ? win.attentionText
                    : refused.running ? Fili.tr("Wait for the installation to finish before closing.")
                    : up.problem !== "" ? up.problem
                    : up.checking ? Fili.tr("Checking for updates…")
                    : win.lastUpdate()
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.sizeSmall
                font.weight: win.attending || up.problem !== "" ? FiliTheme.weightAccent : Font.Normal
                color: win.attending ? win.onAccent : up.problem !== "" && !up.installing ? FiliTheme.danger : FiliTheme.textSecondary
            }
            FiliProgressBar {
                id: progressBar
                visible: up.checking && !up.installing && !win.attending
                anchors { right: detailsButton.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                indeterminate: true
            }
            FiliButton {
                id: detailsButton
                visible: !win.attending
                anchors { right: parent.right; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter; verticalCenterOffset: 1 }
                label: win.detailsOpen ? Fili.tr("Hide Details") : Fili.tr("Show Details")
                onClicked: win.runAction("toggle-details")
            }
        }

        // ---- Confirmation, window actions, About ----------------------------------------------------------------------
        FiliDialog {
            id: confirm
            title: win.count === 1 ? Fili.tr("Install 1 update?") : Fili.tr("Install %1 updates?").replace("%1", win.count)
            confirmLabel: Fili.tr("Install")
            cardWidth: 440
            onAccepted: up.install()
            Text {
                width: parent.width
                wrapMode: Text.Wrap
                text: Fili.tr("Your password is asked for the packages. The installation cannot be interrupted.")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.textSecondary
            }
            Text {
                width: parent.width
                visible: win.report !== null && win.report.reboot
                wrapMode: Text.Wrap
                text: Fili.tr("A restart will be needed afterwards. Nothing restarts on its own.")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                font.weight: FiliTheme.weightAccent
                color: FiliTheme.warning
            }
        }
        FiliWindowPanel {
            id: windowPanel
            anchorRight: width - (toolbar.height - closeButton.height) / 2
            anchorTop: toolbar.height + 1
        }
        FiliAboutCard {
            id: about
            appName: "Arrivage"
            tagline: Fili.tr("The updates of this computer")
            iconSource: "qrc:/qt/qml/Fili/Update/icons/fili-update.svg"
        }
        Settings { id: prefs; up: up }
        FiliTooltip { id: tooltip }
    }
}
