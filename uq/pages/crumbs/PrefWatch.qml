// The low-space warning: whether crumBS watches the drives (`watch --status`, read when the
// Preferences tab opens), switched with `watch --enable` and `watch --disable`.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space

ColumnLayout {
    id: watch

    /// The page (Page.qml).
    property var host
    /// true, false, or null while it isn't known.
    property var on: null
    property string problem: ""
    /// Names the row in the page's changedSettings.
    readonly property string changedKey: "pref:watch"

    function read() {
        if (!watch.host || !watch.host.ctx)
            return;
        watch.host.ctx.command.run("watch-status", [], result => {
            if (Logic.isCancelled(result))
                return;
            watch.on = Space.watchOn(result);
            watch.problem = watch.on === null ? Logic.envelope(result).cli || "crumBS can't tell whether this is on." : "";
        });
    }

    function set(want) {
        watch.host.change("pref:watch", [[want ? "watch-on" : "watch-off", []]], watch.read);
    }

    spacing: 2
    Component.onCompleted: watch.read()

    SettingRow {
        label: "Warn me when a drive is almost full"
        iconName: "dialog-warning"
        help: "crumBS looks once a minute and shows a notification."
        Layout.fillWidth: true

        QQC2.Switch {
            id: toggle
            checked: watch.on === true
            enabled: watch.on !== null && !!watch.host && !watch.host.busy
            Accessible.name: "Warn me when a drive is almost full"
            onToggled: {
                const want = toggle.checked;
                // crumBS's answer moves the switch, not the click.
                toggle.checked = Qt.binding(() => watch.on === true);
                watch.set(want);
            }
        }
    }
    UqLabel {
        text: watch.problem
        visible: text !== ""
        opacity: 0.7
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    Outcome {
        host: watch.host
        noteKey: "pref:watch"
        Layout.fillWidth: true
    }
}
