// One number of crumBS's settings. The arrows and the field stay usable while crumBS saves: the
// new value is written once, a moment after the last change (or when the field is left), and a
// refused one goes back to what crumBS has. A size (`journal_max`) has MB or GB beside it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "prefs.js" as Prefs

ColumnLayout {
    id: num

    /// The page (Page.qml).
    property var host
    property string settingKey
    /// Prefs.configView().
    property var view: null
    readonly property var about: Prefs.KEY_TEXT[num.settingKey]
    readonly property var now: num.view ? num.view.numbers[num.settingKey] : null
    readonly property bool isSize: num.settingKey === "journal_max"
    readonly property string key: "pref:" + num.settingKey
    /// Names the row in the page's changedSettings.
    readonly property string changedKey: num.key
    /// A change that is not written yet.
    property bool pending: false

    /// Shows what crumBS has, unless a change is waiting to be written.
    function sync() {
        if (num.pending || num.now === null || num.now === undefined)
            return;
        if (num.isSize) {
            const parts = Prefs.sizeParts(num.now.value);
            unit.currentIndex = parts.unit === "GB" ? 1 : 0;
            spin.value = parts.count;
        } else {
            spin.value = num.now.value;
        }
    }
    function edited() {
        num.pending = true;
        settle.restart();
    }
    function save() {
        if (!num.pending || !num.host)
            return;
        // Another change is being written: this one waits its turn.
        if (num.host.busy) {
            settle.restart();
            return;
        }
        settle.stop();
        const value = num.isSize ? Prefs.sizeValue(spin.value, unit.currentText) : String(spin.value);
        num.pending = false;
        if (String(num.now.value) === value)
            return;
        num.host.change(num.key, [["config-set", [num.settingKey, value]]], num.sync);
    }

    spacing: 2
    onNowChanged: num.sync()
    Component.onCompleted: num.sync()

    Timer {
        id: settle
        interval: 700
        onTriggered: num.save()
    }
    SettingRow {
        id: line
        label: num.about.label
        iconName: num.about.icon
        Layout.fillWidth: true

        QQC2.Button {
            text: num.now ? "Back to " + num.now.defaultText : ""
            flat: true
            // Settings has a button of its own for this where it marks changed settings.
            visible: !!num.now && num.now.changed && !num.pending && line.marked !== true
            enabled: !!num.host && !num.host.busy
            onClicked: num.host.change(num.key, [["config-reset", [num.settingKey]]], num.sync)
        }
        QQC2.SpinBox {
            id: spin
            from: num.about.min
            to: num.about.max
            editable: true
            Accessible.name: num.about.label
            onValueModified: num.edited()
            onActiveFocusChanged: if (!spin.activeFocus)
                num.save()
        }
        UqComboBox {
            id: unit
            model: ["MB", "GB"]
            visible: num.isSize
            Accessible.name: "Unit"
            onActivated: num.edited()
        }
        UqLabel {
            text: spin.value === 1 ? num.about.one : num.about.unit
            visible: text !== ""
        }
    }
    Outcome {
        host: num.host
        noteKey: num.key
        Layout.fillWidth: true
    }
}
