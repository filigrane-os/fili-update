// fili-panel updates (Arrivage): what is waiting, by source, then the button that opens the application, which does
// the installing. A row whose package has a home page opens it (release notes).
import QtQuick
import QtQuick.Layouts
import Quickshell.Io
import qs.bar
import qs.controls
import qs

ColumnLayout {
    id: view
    spacing: FiliTheme.space1
    // Rows shown per source; the rest is counted on a line and listed by the application
    readonly property int shown: 6
    property var report: null
    readonly property var sources: (report?.sources ?? []).filter(s => s.items.length > 0 || s.error)

    function sourceName(id) {
        return id === "packages" ? FiliI18n.tr("PACKAGES") : id === "restricted" ? FiliI18n.tr("RESTRICTED PACKAGES")
             : id === "distribution" ? "FILIGRANE" : id === "agents" ? FiliI18n.tr("AI AGENTS") : id.toUpperCase();
    }
    function summary() {
        if (!report)
            return FiliI18n.tr("Looking for updates…");
        if (report.count === 0)
            return FiliI18n.tr("The system is up to date");
        const n = report.count === 1 ? FiliI18n.tr("1 update available") : FiliI18n.tr("%1 updates available").replace("%1", report.count);
        return report.download > 0 ? n + " · " + FiliI18n.tr("%1 MB").replace("%1", (report.download / 1e6).toLocaleString(Qt.locale(), "f", 1)) : n;
    }

    Process {
        running: true
        command: ["fili-update", "check", "--json"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    view.report = JSON.parse(text);
                } catch (e) {
                }
            }
        }
    }

    component Note: Text {
        Layout.fillWidth: true
        Layout.leftMargin: FiliTheme.space2
        Layout.rightMargin: FiliTheme.space2
        wrapMode: Text.Wrap
        color: FiliTheme.ardoise
        font { family: FiliTheme.font; pixelSize: FiliTheme.sizeList }
    }

    Note { text: view.summary() }
    Repeater {
        model: view.sources
        ColumnLayout {
            id: source
            required property var modelData
            Layout.fillWidth: true
            spacing: FiliTheme.space1
            PanelSection { text: view.sourceName(source.modelData.id) }
            Repeater {
                model: source.modelData.items.slice(0, view.shown)
                PanelButton {
                    required property var modelData
                    objectName: "updates-item"
                    label: modelData.name
                    // The hash of a commit of Filigrane says nothing: its sentence is the news
                    detail: source.modelData.id === "distribution" ? "" : modelData.action === "hold" ? FiliI18n.tr("held") : modelData.new ?? ""
                    dim: modelData.action === "hold"
                    onClicked: {
                        if (!modelData.homepage)
                            return;
                        FiliPanel.close();
                        FiliTheme.run("xdg-open '" + modelData.homepage.replace(/'/g, "%27") + "'");
                    }
                }
            }
            Note {
                visible: source.modelData.items.length > view.shown
                text: FiliI18n.tr("and %1 more").replace("%1", source.modelData.items.length - view.shown)
            }
            Note {
                visible: !!source.modelData.blocked
                text: FiliI18n.tr("Cannot be updated as it is: %1").replace("%1", source.modelData.blocked ?? "")
            }
            Note {
                visible: !!source.modelData.error
                text: source.modelData.error ?? ""
            }
        }
    }
    Note {
        visible: view.report?.reboot ?? false
        text: FiliI18n.tr("A restart will be needed")
    }
    PanelButton {
        objectName: "updates-open"
        glyph: ""
        label: FiliI18n.tr("Open Arrivage")
        onClicked: {
            FiliPanel.close();
            FiliTheme.run("fili-update");
        }
    }
}
