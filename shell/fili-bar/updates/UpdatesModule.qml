// Arrivage (fili-update): in the drawer while the system is up to date (tray = "idle" in module.toml), in the bar
// with the count while something is waiting. Click = the panel of what is new, with the button
// that opens the application; right click = menu. State: `fili-update check --json` (local lists only, no network),
// read at the start, every hour and each time the updater or watch-void asks for a refresh (signal 16).
import QtQuick
import Quickshell.Io
import qs
import qs.bar

BarModule {
    id: updates
    panel: "updates"
    panelSource: Qt.resolvedUrl("UpdatesPanel.qml")
    anchorItem: item
    property int count: 0

    function refresh() {
        read.running = true;
    }
    Process {
        id: read
        command: ["fili-update", "check", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    updates.count = JSON.parse(text).count;
                } catch (e) {
                }
            }
        }
    }
    // Automatic updates (docs/automatic-updates.md of the application): the hourly tick. It returns at once while they are
    // off, not due, on battery or, by default, while the session is in use (swayidle gives the idle tick)
    Process {
        id: tick
        command: ["fili-update", "auto", "tick"]
    }
    Component.onCompleted: refresh()
    Timer {
        running: true
        repeat: true
        interval: 3600000
        onTriggered: {
            updates.refresh();
            tick.running = true;
        }
    }
    Connections {
        target: FiliShell
        function onRefresh(n) {
            if (n === 16)
                updates.refresh();
        }
    }

    BarRow {
        BarScript {
            id: item
            panelNeedsVisible: true
            objectName: "updates"
            title: "Arrivage"
            colors: ({ idle: FiliTheme.barMuted })
            value: updates.count === 0 ? {
                text: "\uf021",
                "class": "idle",
                tooltip: { title: "Arrivage", text: FiliI18n.tr("The system is up to date"), hint: FiliI18n.tr("click: what is new · right click: menu") }
            } : {
                text: " " + updates.count,
                tooltip: {
                    title: "Arrivage",
                    text: updates.count === 1 ? FiliI18n.tr("1 update available") : FiliI18n.tr("%1 updates available").replace("%1", updates.count),
                    hint: FiliI18n.tr("click: what is new · right click: menu")
                }
            }
            hover.onLeftClicked: updates.togglePanel(hover)
            hover.onRightClicked: updates.contextMenu([{ glyph: "", text: FiliI18n.tr("Open Arrivage"), cmd: "fili-update", app: true },
                                                       { glyph: "", text: FiliI18n.tr("Check now"), cmd: "fili-update check --refresh >/dev/null; \"$HOME/.local/bin/fili-shell\" bar refresh 16" }], item)
        }
    }
}
