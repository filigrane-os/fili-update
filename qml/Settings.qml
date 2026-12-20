// Settings of Arrivage (fili-update): the update channel and the automatic updates (docs/channels.md,
// docs/automatic-updates.md). Each change runs `fili-update channel set` or `fili-update auto …` (src/bridge.rs); the
// administrator's password is asked by the system for a channel and for turning automatic updates on. Nothing here
// installs anything by itself.
import QtQuick
import Fili.Update
import Fili.UI

FiliSettings {
    id: settings
    required property var up
    readonly property var channel: JSON.parse(up.channel)
    readonly property var auto: JSON.parse(up.automatic)
    readonly property bool busy: up.configuring || up.installing
    pages: [{ id: "channel", label: Fili.tr("Channel") }, { id: "automatic", label: Fili.tr("Automatic Updates") }]

    readonly property var channels: [
        { id: "stable", label: Fili.tr("Stable"), text: Fili.tr("Released versions, tested first on the other channels. Recommended.") },
        { id: "test", label: Fili.tr("Test"), text: Fili.tr("The next versions, a few days before stable, to try them and report problems.") },
        { id: "dev", label: Fili.tr("Development"), text: Fili.tr("Every change as soon as it is made. Things can break.") }
    ]

    component Title: Text {
        width: parent.width
        elide: Text.ElideRight
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.sizeList
        font.weight: FiliTheme.weightAccent
        color: FiliTheme.text
    }
    component Note: Text {
        width: parent.width
        wrapMode: Text.Wrap
        font.family: FiliTheme.font
        font.pixelSize: FiliTheme.sizeSmall
        color: FiliTheme.textSecondary
    }
    // A label on the left, a switch on the right; the label wraps rather than going under the switch
    component SwitchRow: Item {
        id: row
        property string label
        property bool checked
        property bool switchable: !settings.busy
        signal toggled()
        width: parent.width
        height: Math.max(rowLabel.implicitHeight, rowSwitch.height) + FiliTheme.space1
        Text {
            id: rowLabel
            anchors { left: parent.left; right: rowSwitch.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
            wrapMode: Text.Wrap
            text: row.label
            opacity: row.switchable ? 1 : 0.4
            font.family: FiliTheme.font
            font.pixelSize: FiliTheme.size
            color: FiliTheme.text
        }
        FiliSwitch {
            id: rowSwitch
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            label: row.label
            checked: row.checked
            switchable: row.switchable
            onToggled: row.toggled()
        }
    }

    // ---- Channel ----------------------------------------------------------------------------------------------------
    Column {
        visible: settings.page === "channel"
        width: parent.width
        spacing: FiliTheme.space3
        Title { text: Fili.tr("Update Channel") }
        Note { text: Fili.tr("Which versions of Filigrane this computer receives: its packages and, when it has one, the branch of its copy of Filigrane. Changing it asks for an administrator password.") }
        Repeater {
            model: settings.channels
            Column {
                required property var modelData
                width: parent.width
                spacing: FiliTheme.space1
                FiliRadioButton {
                    label: modelData.label
                    checked: settings.channel !== null && settings.channel.channel === modelData.id
                    enabledState: !settings.busy
                    onClicked: settings.up.setChannel(modelData.id)
                }
                Note { leftPadding: 16 + FiliTheme.space2; text: modelData.text }
            }
        }
        Note {
            visible: settings.channel !== null && settings.channel.mismatch !== null
            text: settings.channel !== null && settings.channel.mismatch !== null ? settings.channel.mismatch : ""
            color: FiliTheme.warning
        }
        Note {
            visible: settings.channel !== null && settings.channel.channel !== "stable"
            text: Fili.tr("Back on stable, the newer packages stay until stable catches up: nothing is downgraded.")
        }
        Note {
            visible: settings.up.problem !== "" && !settings.up.installing
            text: settings.up.problem
            color: FiliTheme.danger
        }
    }

    // ---- Automatic updates ------------------------------------------------------------------------------------------
    Column {
        visible: settings.page === "automatic"
        width: parent.width
        spacing: FiliTheme.space3
        Title { text: Fili.tr("Automatic Updates") }
        SwitchRow {
            label: Fili.tr("Install updates automatically")
            checked: settings.auto !== null && settings.auto.on
            onToggled: settings.up.setAutomatic(!(settings.auto !== null && settings.auto.on))
        }
        Note { text: Fili.tr("The packages are updated without asking, with a snapshot before when snapper is set up. Turning this on asks for an administrator password once. The computer never restarts by itself: a notification says when a restart is needed.") }
        Item {
            width: parent.width
            height: frequency.height
            Text {
                opacity: frequency.enabledState ? 1 : 0.4
                anchors { left: parent.left; right: frequency.left; rightMargin: FiliTheme.space3; verticalCenter: parent.verticalCenter }
                elide: Text.ElideRight
                text: Fili.tr("Frequency")
                font.family: FiliTheme.font
                font.pixelSize: FiliTheme.size
                color: FiliTheme.text
            }
            FiliSelect {
                id: frequency
                anchors.right: parent.right
                width: 160
                model: [{ label: Fili.tr("Every day"), value: "daily" }, { label: Fili.tr("Every week"), value: "weekly" }]
                current: settings.auto !== null ? settings.auto.frequency : "daily"
                enabledState: !settings.busy && settings.auto !== null && settings.auto.on
                onPicked: value => settings.up.setAutomaticOption("frequency", value)
            }
        }
        SwitchRow {
            label: Fili.tr("Only while the computer is not in use")
            checked: settings.auto !== null && settings.auto.idle
            switchable: !settings.busy && settings.auto !== null && settings.auto.on
            onToggled: settings.up.setAutomaticOption("idle", settings.auto.idle ? "false" : "true")
        }
        SwitchRow {
            label: Fili.tr("Also on battery")
            checked: settings.auto !== null && settings.auto.on_battery
            switchable: !settings.busy && settings.auto !== null && settings.auto.on
            onToggled: settings.up.setAutomaticOption("on_battery", settings.auto.on_battery ? "false" : "true")
        }
        SwitchRow {
            label: Fili.tr("Notify me of what was installed")
            checked: settings.auto !== null && settings.auto.notify
            switchable: !settings.busy && settings.auto !== null && settings.auto.on
            onToggled: settings.up.setAutomaticOption("notify", settings.auto.notify ? "false" : "true")
        }
        Note {
            visible: settings.auto !== null && settings.auto.last !== null
            text: {
                const last = settings.auto !== null ? settings.auto.last : null;
                if (!last)
                    return "";
                const when = new Date(last.tried * 1000).toLocaleString(Qt.locale(), Locale.ShortFormat);
                if (last.failed)
                    return Fili.tr("Last automatic update, %1: failed (%2)").replace("%1", when).replace("%2", last.failed);
                return Fili.tr("Last automatic update, %1: %2 package(s) installed").replace("%1", when).replace("%2", last.updated.length);
            }
        }
        Note {
            visible: settings.up.problem !== "" && !settings.up.installing
            text: settings.up.problem
            color: FiliTheme.danger
        }
    }
}
