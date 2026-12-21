// One list of folders of crumBS's settings: its entries, what applies while it is empty, and a
// field and a folder picker to add to it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Dialogs
import QtQuick.Layouts
import org.uq.settings
import "prefs.js" as Prefs

ColumnLayout {
    id: list

    /// The page (Page.qml).
    property var host
    property string settingKey
    /// Prefs.configView().
    property var view: null
    readonly property var about: Prefs.KEY_TEXT[list.settingKey]
    readonly property var now: list.view ? list.view.lists[list.settingKey] : null
    readonly property string key: "pref:" + list.settingKey
    readonly property bool ready: !!list.host && !list.host.busy

    function add(path) {
        if (!list.ready || path === "")
            return;
        list.host.change(list.key, [["config-add", [list.settingKey, path]]]);
        entry.text = "";
    }

    spacing: 4

    FolderDialog {
        id: picker
        title: list.about.label
        onAccepted: list.add(Prefs.folderPath(selectedFolder))
    }
    SettingRow {
        label: list.about.label
        iconName: list.about.icon
        help: list.about.help
        Layout.fillWidth: true

        QQC2.Button {
            text: "Choose a folder…"
            icon.name: "folder-open"
            enabled: list.ready
            onClicked: picker.open()
        }
    }
    UqLabel {
        text: list.now ? list.now.note : ""
        visible: !!list.now && list.now.entries.length === 0
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
    }
    Repeater {
        model: list.now ? list.now.entries : []

        RowLayout {
            required property string modelData
            spacing: 8
            Layout.fillWidth: true

            UqLabel {
                text: modelData
                wrapMode: Text.WrapAnywhere
                Layout.fillWidth: true
            }
            QQC2.Button {
                text: "Remove"
                flat: true
                enabled: list.ready
                onClicked: list.host.change(list.key, [["config-remove", [list.settingKey, modelData]]])
            }
        }
    }
    RowLayout {
        spacing: 8
        Layout.fillWidth: true

        QQC2.TextField {
            id: entry
            placeholderText: list.about.placeholder
            inputMethodHints: Qt.ImhNoPredictiveText
            Accessible.name: list.about.label
            Layout.fillWidth: true
            onAccepted: list.add(entry.text.trim())
        }
        QQC2.Button {
            text: "Add"
            enabled: list.ready && entry.text.trim() !== ""
            onClicked: list.add(entry.text.trim())
        }
    }
    Outcome {
        host: list.host
        noteKey: list.key
        Layout.fillWidth: true
    }
}
