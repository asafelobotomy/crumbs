// The switch for one kind of file: what it is, how much was found, and whether crumBS looks for it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "prefs.js" as Prefs

ColumnLayout {
    id: kind

    /// The page (Page.qml).
    property var host
    /// One entry of Prefs.kinds().
    property var about
    /// Prefs.configView().
    property var view: null
    readonly property string key: "pref:category:" + kind.about.category
    /// Names the row in the page's changedSettings.
    readonly property string changedKey: kind.key
    readonly property string found: kind.host ? kind.host.foundText(kind.about.category) : ""

    spacing: 2

    SettingRow {
        label: kind.about.label
        iconName: kind.about.icon
        help: kind.about.help
        Layout.fillWidth: true

        UqLabel {
            text: kind.found
            visible: text !== ""
            opacity: 0.7
        }
        QQC2.Switch {
            id: toggle
            checked: Prefs.categoryOn(kind.about.category, kind.view)
            enabled: !!kind.host && !kind.host.busy
            Accessible.name: kind.about.label
            onToggled: {
                const want = toggle.checked;
                // Show crumBS's answer, not the click: the file is followed, so the switch moves
                // once the change is written.
                toggle.checked = Qt.binding(() => Prefs.categoryOn(kind.about.category, kind.view));
                kind.host.change(kind.key, Prefs.categorySteps(kind.about.category, want, kind.view));
            }
        }
    }
    Outcome {
        host: kind.host
        noteKey: kind.key
        Layout.fillWidth: true
    }
}
