// Space you can free (your own files): `scan` runs when the page opens and on Refresh. The total
// heads the card, a ring chart shares it out by category (SpacePie), and each category has a bar
// for its size next to the biggest one.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "overview.js" as Overview

ColumnLayout {
    id: section

    property var host
    property bool loading: false
    // A refresh asked for while a scan runs (say, after a clean) scans once more when it ends,
    // so the sizes shown never come from a scan that started before the change.
    property bool again: false
    property var view: Overview.emptyView()
    /// The answer of `scan-off`: how much the switched-off kinds hold. null until it is read.
    property var offView: null
    property bool sizingOff: false
    /// Counts what makes `offView` out of date, so an answer asked for before it is not kept.
    property int offAge: 0
    /// A setting changed: the sizes are read again when the overview is next on screen.
    property bool stale: false
    readonly property var offRows: Overview.offRows(section.view, section.offView)

    /// Sizes the switched-off kinds, once, when the overview is really on screen: build folders
    /// can take a while, and Settings opens pages in the background.
    function sizeOff() {
        if (section.offView !== null || section.sizingOff || !section.visible || section.loading || section.view.switchedOff.length === 0)
            return;
        section.sizingOff = true;
        const age = section.offAge;
        section.host.ctx.command.run("scan-off", [], result => {
            section.sizingOff = false;
            if (age !== section.offAge)
                section.sizeOff();
            else if (!Logic.isCancelled(result))
                section.offView = Overview.spaceView(result);
        });
    }

    function forgetOff() {
        section.offView = null;
        section.offAge++;
    }

    /// The page's refresh() when uQ shows it again: the same read as Refresh.
    function reread() {
        section.refresh();
    }

    function refresh() {
        if (!section.host || !section.host.ctx)
            return;
        if (section.loading) {
            section.again = true;
            return;
        }
        section.loading = true;
        if (section.stale) {
            section.stale = false;
            section.forgetOff();
        }
        section.host.ctx.command.run("scan", [], result => {
            if (!Logic.isCancelled(result)) {
                const was = section.view.switchedOff.map(c => c.category).join();
                section.view = Overview.spaceView(result);
                // Another kind was switched off, here or in the config file.
                if (section.view.switchedOff.map(c => c.category).join() !== was)
                    section.forgetOff();
            }
            section.loading = false;
            if (section.again) {
                section.again = false;
                section.refresh();
            }
        });
    }

    spacing: 12
    onLoadingChanged: section.sizeOff()
    onVisibleChanged: {
        if (section.visible && section.stale)
            section.refresh();
        else
            section.sizeOff();
    }

    SettingRow {
        settingId: "space"
        iconName: "drive-harddisk"
        label: section.loading && section.view.rows.length === 0 ? "Looking…" : (section.view.totalText || "Space you can free")
        highlight: section.host ? section.host.highlight : ""
        Layout.fillWidth: true

        QQC2.Button {
            text: "Refresh"
            enabled: !section.loading
            onClicked: {
                // Asked for: the switched-off kinds are sized again too.
                section.stale = true;
                section.refresh();
            }
        }
    }
    // While a scan runs: a moving bar and what it is doing, so the total doesn't appear from
    // nowhere. The last answer stays on screen under it until the new one is in.
    ColumnLayout {
        visible: section.loading
        spacing: 4
        Layout.fillWidth: true

        QQC2.ProgressBar {
            indeterminate: true
            Layout.fillWidth: true
        }
        UqLabel {
            text: "Looking through caches, logs, the trash and old downloads. This can take a minute on a big disk."
            wrapMode: Text.Wrap
            opacity: 0.7
            Layout.fillWidth: true
        }
    }
    ErrorCard {
        title: "Couldn't look for space you can free"
        detail: section.view.problem
        visible: section.view.problem !== ""
        Layout.fillWidth: true
    }
    SpacePie {
        host: section.host
        view: section.view
        Layout.fillWidth: true
        Layout.bottomMargin: 4
    }
    Repeater {
        model: section.view.rows

        CategoryRow {
            required property var modelData
            host: section.host
            item: modelData
            after: () => section.refresh()
            Layout.fillWidth: true
        }
    }
    UqLabel {
        text: section.view.unavailable
        visible: text !== ""
        wrapMode: Text.Wrap
        opacity: 0.7
        Layout.fillWidth: true
    }
    // What is switched off, so that space is never hidden: sized once, after the first scan.
    UqLabel {
        text: "Switched off"
        font.bold: true
        visible: section.offRows.length > 0
        Layout.topMargin: 8
    }
    QQC2.ProgressBar {
        indeterminate: true
        visible: section.sizingOff
        Layout.fillWidth: true
    }
    Repeater {
        model: section.offRows

        CategoryRow {
            required property var modelData
            host: section.host
            item: modelData
            off: true
            after: () => section.refresh()
            Layout.fillWidth: true
        }
    }
}
