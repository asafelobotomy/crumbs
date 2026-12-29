// The dashboard: how full the drives are, how much can be freed now and from what, a tile for
// each way of freeing space with what it has found, what is worth a look, and what was cleaned
// lately. It reads only; every change is made on a tab.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.uq.settings
import "qrc:/crumbs/page" as Page
import "qrc:/crumbs/page/logic.js" as Logic
import "qrc:/crumbs/page/space.js" as Space
import "qrc:/crumbs/page/storage.js" as Storage

SettingsTab {
    id: dash

    property var host
    /// The sections on the other tabs, for what they have found.
    property var space
    property var system
    property var big
    property var dupes
    property var apps
    property var leftovers
    property var recent
    /// Automatic clean-up and the low-space warning: true, false, or null while unknown.
    property var upkeepOn: null
    property string upkeepLast: ""
    property var watchOn: null
    readonly property int tileColumns: Math.max(1, Math.min(3, Math.floor(dash.width / (Theme.bodySize * 30))))

    /// Open the tab with this key.
    signal open(string key)

    function readStatus() {
        if (!dash.host || !dash.host.ctx)
            return;
        dash.host.ctx.command.run("upkeep-status", [], result => {
            const view = Storage.upkeepView(result);
            dash.upkeepOn = view.on;
            dash.upkeepLast = view.last;
        });
        dash.host.ctx.command.run("watch-status", [], result => dash.watchOn = Space.watchOn(result));
    }

    function refresh() {
        if (!dash.host || !dash.host.ctx)
            return;
        dash.host.refreshDrives();
        dash.space.stale = true;
        dash.space.refresh();
        tips.refresh();
        dash.readStatus();
    }

    function onOff(value) {
        return value === null ? "Unknown" : (value ? "On" : "Off");
    }

    title: "Dashboard"
    summary: "Your drives, and what crumBS can free on them."
    // Switched on or off on the Preferences tab: read again when the dashboard is back.
    onVisibleChanged: if (dash.visible) dash.readStatus()

    headerItems: PillButton {
        objectName: "dashRefresh"
        text: "Look again"
        iconName: "refresh"
        enabled: !!dash.space && !dash.space.loading
        onClicked: dash.refresh()
    }

    ErrorCard {
        title: "Couldn't read the drives"
        detail: dash.host ? dash.host.drives.problem : ""
        visible: detail !== ""
        Layout.fillWidth: true
    }
    GridLayout {
        columns: dash.tileColumns
        columnSpacing: Theme.pad * 0.75
        rowSpacing: Theme.pad * 0.75
        visible: !!dash.host && dash.host.drives.rows.length > 0
        Layout.fillWidth: true

        Repeater {
            model: dash.host ? dash.host.drives.rows : []

            DriveTile {
                required property var modelData
                drive: modelData
                Layout.fillWidth: true
                Layout.preferredWidth: 1
            }
        }
    }

    SettingsCard {
        title: "Space you can free"
        iconName: "edit-clear-all"
        help: "Caches and old files crumBS found in your home folder. Nothing is removed until you say so on the Clean up tab."
        wide: true
        Layout.fillWidth: true

        RowLayout {
            spacing: Theme.pad
            Layout.fillWidth: true

            ColumnLayout {
                spacing: 2
                Layout.fillWidth: true

                UqLabel {
                    objectName: "dashTotal"
                    text: dash.space.loading && dash.space.view.rows.length === 0 ? "Looking…" : (dash.space.view.totalText || "Not looked yet")
                    font.pointSize: Math.round(Theme.bodySize * 2.6)
                    font.weight: Font.DemiBold
                }
                UqLabel {
                    text: dash.space.view.problem !== "" ? dash.space.view.problem
                        : (dash.space.view.total > 0 ? "in " + Logic.plural(dash.space.view.rows.filter(r => r.total > 0).length, "kind", "kinds") + " of files you can do without"
                        : "Caches, the trash, logs and old downloads")
                    color: dash.space.view.problem !== "" ? Theme.error : Theme.textMuted
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
            }
            PillButton {
                objectName: "dashClean"
                text: "Review and clean up"
                iconName: "clean"
                onClicked: dash.open("clean")
            }
            PillButton {
                objectName: "dashWizard"
                text: "Guided cleanup"
                primary: true
                iconName: "wizard"
                onClicked: dash.open("wizard")
            }
        }
        ProgressBar {
            indeterminate: true
            visible: dash.space.loading
            Layout.fillWidth: true
        }
        Page.SpacePie {
            host: dash.host
            view: dash.space.view
            Layout.fillWidth: true
            Layout.topMargin: Theme.gap
        }
    }

    UqLabel {
        text: "Ways to free space"
        font.bold: true
        font.pointSize: Theme.bodySize + 1
        Accessible.role: Accessible.Heading
        Layout.topMargin: Theme.gap
    }
    GridLayout {
        columns: dash.tileColumns
        columnSpacing: Theme.pad * 0.75
        rowSpacing: Theme.pad * 0.75
        Layout.fillWidth: true

        ToolTile {
            objectName: "tile-clean"
            text: "Clean up"
            iconName: "clean"
            looking: dash.space.loading && dash.space.view.rows.length === 0
            reading: dash.space.view.totalText
            about: "Caches, the trash, logs and old downloads in your home folder"
            onClicked: dash.open("clean")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-system"
            text: "System"
            iconName: "system"
            looking: dash.system.loading
            reading: dash.system.checked ? dash.system.view.totalText : ""
            about: "Old packages, the journal and snapshots. Cleaning asks for your password."
            onClicked: dash.open("system")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-big"
            text: "Big files"
            iconName: "big"
            looking: dash.big.loading && !dash.big.loaded
            reading: dash.big.loaded ? (dash.big.view.rows.length > 0 ? Logic.plural(dash.big.view.rows.length, "big file", "big files") : "None found") : ""
            about: "Files of 100 MB or more, and when you last opened them"
            onClicked: dash.open("big")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-folders"
            text: "Folders"
            iconName: "folders"
            reading: "Where the space is"
            about: "Which folders take the space, and which grew lately"
            onClicked: dash.open("folders")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-duplicates"
            text: "Duplicates"
            iconName: "duplicates"
            looking: dash.dupes.loading
            reading: dash.dupes.view !== null ? (dash.dupes.view.groups.length > 0 ? Logic.plural(dash.dupes.view.groups.length, "file", "files") + " here twice" : "None found") : ""
            about: "Files that are the same, byte for byte. Store them once or trash a copy."
            onClicked: dash.open("duplicates")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-apps"
            text: "Apps"
            iconName: "apps"
            looking: dash.apps.loading && !dash.apps.loaded
            reading: dash.apps.loaded ? Logic.plural(dash.apps.all.length, "app", "apps") + " · " + dash.apps.totalText : ""
            about: "Uninstall an app with everything it leaves behind"
            onClicked: dash.open("apps")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
        ToolTile {
            objectName: "tile-leftovers"
            text: "Leftovers"
            iconName: "leftovers"
            looking: dash.leftovers.loading && !dash.leftovers.loaded
            reading: dash.leftovers.loaded ? (dash.leftovers.rows.length > 0 ? Logic.plural(dash.leftovers.rows.length, "leftover", "leftovers") : "None found") : ""
            about: "Files of apps you removed long ago"
            onClicked: dash.open("leftovers")
            Layout.fillWidth: true
            Layout.preferredWidth: 1
        }
    }

    SettingsCard {
        title: "Worth a look"
        iconName: "dialog-information"
        help: "Space crumBS sees but leaves to you or another app."
        visible: tips.view.rows.length > 0 || tips.view.problem !== ""
        wide: true
        Layout.fillWidth: true
        Layout.topMargin: Theme.gap

        Page.AdviceSection {
            id: tips
            host: dash.host
            Layout.fillWidth: true
        }
    }

    SettingsCard {
        title: "Lately"
        iconName: "document-open-recent"
        wide: true
        Layout.fillWidth: true

        UqLabel {
            text: "Nothing has been cleaned up yet."
            visible: dash.recent.loaded && dash.recent.rows.length === 0
            color: Theme.textMuted
            Layout.fillWidth: true
        }
        Repeater {
            model: dash.recent.rows.slice(0, 3)

            RowLayout {
                required property var modelData
                spacing: Theme.gap
                Layout.fillWidth: true

                UqLabel {
                    text: modelData.title
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: modelData.time + " · " + modelData.sizeText
                    color: Theme.textMuted
                }
            }
        }
        Button {
            text: "All recent cleanups"
            flat: true
            visible: dash.recent.rows.length > 0
            onClicked: dash.open("history")
            Layout.alignment: Qt.AlignLeft
        }
        Rectangle {
            implicitHeight: 1
            color: Theme.line
            Layout.fillWidth: true
        }
        SettingRow {
            objectName: "dashUpkeep"
            label: "Clean up by itself: " + dash.onOff(dash.upkeepOn) + (dash.upkeepLast !== "" ? ". " + dash.upkeepLast : "")
            help: "Once a day, crumBS can empty old trash and delete caches nothing has used. Off until you switch it on."
            Layout.fillWidth: true

            Button {
                text: "Change"
                flat: true
                Accessible.name: "Change automatic clean-up"
                onClicked: dash.open("preferences")
            }
        }
        SettingRow {
            objectName: "dashWatch"
            label: "Warn when a drive fills up: " + dash.onOff(dash.watchOn)
            Layout.fillWidth: true

            Button {
                text: "Change"
                flat: true
                Accessible.name: "Change the low-space warning"
                onClicked: dash.open("preferences")
            }
        }
    }
}
