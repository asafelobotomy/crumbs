// Preferences: crumBS's own settings file, read with `crumbs config show` (followed from the
// first time the tab opens) and changed one key at a time with `crumbs config set|add|remove|
// reset`. crumBS checks every value before it writes, so a refusal is shown under its row and
// the file is left as it was. The rows are made from fixed lists, never from the answer, so a
// change that is read back does not rebuild the row being edited.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "prefs.js" as Prefs

SettingsTab {
    id: tab

    property var host
    property var view: null
    property var watching: null
    /// The rows that aren't at their default (Page.qml's changedSettings).
    readonly property var changed: Prefs.changedRows(tab.view, {
        watch: watchRow.item ? watchRow.item.on : null,
        upkeep: upkeepRow.item ? upkeepRow.item.view.on : null
    })
    readonly property bool ready: tab.view !== null && tab.view.problem === ""

    function show(result) {
        if (Logic.isCancelled(result) || (result && result.error === "already running"))
            return;
        tab.view = Prefs.configView(result);
    }

    /// Puts one of them back.
    function putBack(row) {
        if (row === "pref:watch" && watchRow.item)
            watchRow.item.set(false);
        else if (row === "pref:upkeep" && upkeepRow.item)
            upkeepRow.item.set(false);
        else
            tab.host.change(row, Prefs.resetSteps(row, tab.view));
    }

    function start() {
        if (tab.host && tab.host.ctx && tab.watching === null)
            tab.watching = tab.host.ctx.command.watch("config", tab.show);
    }

    /// Follows the file from the first time the tab is shown, also when Settings opens the page
    /// on this tab.
    function autoload() {
        if (tab.visible)
            tab.start();
    }

    title: "Preferences"
    iconName: "configure"
    onVisibleChanged: tab.autoload()

    Connections {
        target: tab.host
        function onCtxChanged() {
            tab.autoload();
        }
    }

    ErrorCard {
        title: "Couldn't read crumBS's settings"
        detail: tab.view ? tab.view.problem : ""
        visible: tab.view !== null && tab.view.problem !== ""
        Layout.fillWidth: true
    }
    SettingsCard {
        title: "Look for in your files"
        iconName: "user-home"
        help: "Switched-off kinds are left out of the space you can free and of Clean up."
        visible: tab.ready
        Layout.fillWidth: true

        SettingRow {
            settingId: "preferences"
            iconName: "edit-clear-all"
            label: "Kinds of files crumBS looks for"
            highlight: tab.host ? tab.host.highlight : ""
            Layout.fillWidth: true
        }
        Repeater {
            model: tab.ready ? Prefs.kinds(false) : []

            PrefKind {
                required property var modelData
                host: tab.host
                view: tab.view
                about: modelData
                Layout.fillWidth: true
            }
        }
    }
    SettingsCard {
        title: "Look for in the whole system"
        iconName: "computer"
        help: "Cleaning these asks for your password."
        visible: tab.ready
        Layout.fillWidth: true

        Repeater {
            model: tab.ready ? Prefs.kinds(true) : []

            PrefKind {
                required property var modelData
                host: tab.host
                view: tab.view
                about: modelData
                Layout.fillWidth: true
            }
        }
    }
    SettingsCard {
        title: "Ages and limits"
        iconName: "chronometer"
        help: "When files count as old, and how much is kept. Changes save by themselves."
        visible: tab.ready
        Layout.fillWidth: true

        Repeater {
            model: tab.ready ? Prefs.LIMIT_KEYS : []

            PrefNumber {
                required property string modelData
                host: tab.host
                view: tab.view
                settingKey: modelData
                Layout.fillWidth: true
            }
        }
    }
    SettingsCard {
        title: "When a drive fills up"
        iconName: "drive-harddisk"
        visible: tab.ready
        Layout.fillWidth: true

        Loader {
            id: watchRow
            // The warning's state is asked for once the tab is really open.
            active: tab.ready
            Layout.fillWidth: true
            sourceComponent: PrefWatch {
                host: tab.host
            }
        }
        PrefNumber {
            host: tab.host
            view: tab.view
            settingKey: "low_space_percent"
            Layout.fillWidth: true
        }
    }
    SettingsCard {
        title: "Clean up by itself"
        iconName: "chronometer"
        help: "Off unless you switch it on. What crumBS did is in History."
        visible: tab.ready
        Layout.fillWidth: true

        Loader {
            id: upkeepRow
            active: tab.ready
            Layout.fillWidth: true
            sourceComponent: PrefUpkeep {
                host: tab.host
            }
        }
        Repeater {
            model: tab.ready ? Prefs.UPKEEP_KEYS : []

            PrefNumber {
                required property string modelData
                host: tab.host
                view: tab.view
                settingKey: modelData
                Layout.fillWidth: true
            }
        }
    }
    SettingsCard {
        title: "Folders"
        iconName: "folder"
        help: "Each entry starts with / or ~/, your home folder."
        visible: tab.ready
        Layout.fillWidth: true

        Repeater {
            model: tab.ready ? Prefs.FOLDER_KEYS : []

            PrefFolders {
                required property string modelData
                host: tab.host
                view: tab.view
                settingKey: modelData
                Layout.fillWidth: true
            }
        }
    }
    SettingsCard {
        title: "Start over"
        iconName: "edit-undo"
        visible: tab.ready
        Layout.fillWidth: true

        SettingRow {
            label: tab.view && tab.view.changed > 0 ? Logic.plural(tab.view.changed, "setting differs", "settings differ") + " from the default" : "Everything is at its default"
            iconName: "edit-undo"
            help: tab.view && tab.view.path !== "" ? "Saved in " + tab.view.path : ""
            Layout.fillWidth: true

            QQC2.Button {
                text: "Reset all…"
                enabled: !!tab.host && !tab.host.busy && !!tab.view && tab.view.changed > 0
                onClicked: tab.host.resetSettings()
            }
        }
        Outcome {
            host: tab.host
            noteKey: "pref:all"
            Layout.fillWidth: true
        }
    }
}
