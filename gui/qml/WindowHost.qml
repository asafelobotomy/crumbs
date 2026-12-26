// What the Settings page (Page.qml) is to its sections, for this window: the `host` every section
// of uq/pages/crumbs takes. One change runs at a time, and what each said is kept by row.
import QtQuick
import "qrc:/crumbs/page/logic.js" as Logic
import "qrc:/crumbs/page/host.js" as PageHost
import "qrc:/crumbs/page/space.js" as Space
import "qrc:/crumbs/page/overview.js" as Overview

QtObject {
    id: host

    property var ctx: null
    /// Settings' search highlight; the window has none.
    readonly property string highlight: ""
    property string workingKey: ""
    property string workingCommand: ""
    readonly property bool busy: host.workingKey !== ""
    property var notes: ({})
    property var openRows: ({})
    /// The drives (Space.drivesView), read when the window opens and after every change.
    property var drives: ({ rows: [], problem: "" })
    property bool drivesRead: false
    /// The space views that have sizes by kind, for the Settings tab's "3.6 GB" beside a kind.
    property var sizedViews: []

    /// A change finished (not cancelled).
    signal wrote()
    /// A setting was changed: the sizes are out of date.
    signal settingsChanged()

    function toggleRow(key) {
        host.openRows = Logic.withNote(host.openRows, key, host.openRows[key] !== true);
    }

    function noteFor(key) {
        return host.notes[key] || null;
    }

    function errorColor() {
        return Theme.error;
    }

    function accentColor() {
        return Theme.accent;
    }

    function write(key, command, args, done, sectionKey) {
        PageHost.write(host, key, command, args, done, sectionKey, () => {
            host.refreshDrives();
            host.wrote();
        });
    }

    function runOne(key, command, args, done) {
        return PageHost.runOne(host, key, command, args, result => {
            done(result);
            if (!Logic.isCancelled(result)) {
                host.refreshDrives();
                host.wrote();
            }
        });
    }

    function change(key, steps, done) {
        PageHost.change(host, key, steps, done, () => host.settingsChanged());
    }

    function foundText(category) {
        return Overview.foundText(category, host.sizedViews);
    }

    function resetSettings() {
        host.write("pref:all", "config-reset-all", [], () => host.settingsChanged());
    }

    function refreshDrives() {
        if (!host.ctx)
            return;
        host.ctx.command.run("drives", [], result => {
            if (!Logic.isCancelled(result)) {
                host.drives = Space.drivesView(result);
                host.drivesRead = true;
            }
        });
    }
}
