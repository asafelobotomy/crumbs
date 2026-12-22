// The automatic cleanup: whether crumBS cleans up once a day (`upkeep --status`, read when the
// Preferences tab opens), switched with `upkeep --enable` (which asks first) and `--disable`.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "storage.js" as Storage

ColumnLayout {
    id: upkeep

    /// The page (Page.qml).
    property var host
    /// Names the row in the page's changedSettings.
    readonly property string changedKey: "pref:upkeep"
    property var view: ({ on: null, last: "", note: "", problem: "" })

    function read() {
        if (!upkeep.host || !upkeep.host.ctx)
            return;
        upkeep.host.ctx.command.run("upkeep-status", [], result => {
            if (!Logic.isCancelled(result))
                upkeep.view = Storage.upkeepView(result);
        });
    }

    function set(want) {
        upkeep.host.write("pref:upkeep", want ? "upkeep-on" : "upkeep-off", [], result => {
            // The switch says it worked; only a refusal needs words.
            if (Storage.worked(result))
                upkeep.host.notes = Logic.withNote(upkeep.host.notes, "pref:upkeep", null);
            upkeep.read();
        });
    }

    spacing: 2
    Component.onCompleted: upkeep.read()

    SettingRow {
        settingId: "upkeep"
        label: "Clean up once a day"
        iconName: "chronometer"
        help: "Deletes old trash, and caches no app has used for a while. Apps that are open, AI models and code projects are left alone."
        highlight: upkeep.host ? upkeep.host.highlight : ""
        Layout.fillWidth: true

        QQC2.Switch {
            id: toggle
            checked: upkeep.view.on === true
            enabled: upkeep.view.on !== null && !!upkeep.host && !upkeep.host.busy
            Accessible.name: "Clean up once a day"
            onToggled: {
                const want = toggle.checked;
                // crumBS's answer moves the switch, not the click.
                toggle.checked = Qt.binding(() => upkeep.view.on === true);
                upkeep.set(want);
            }
        }
    }
    UqLabel {
        text: upkeep.view.problem !== "" ? upkeep.view.problem : [upkeep.view.note, upkeep.view.last].filter(t => t !== "").join(" ")
        visible: text !== ""
        opacity: 0.7
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    Outcome {
        host: upkeep.host
        noteKey: "pref:upkeep"
        Layout.fillWidth: true
    }
}
