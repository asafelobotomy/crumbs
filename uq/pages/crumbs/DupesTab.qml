// Duplicates: files that are here more than once, looked for only when asked (it reads them). A
// drive that can stores the copies once and keeps every file; else a copy can go to the trash.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space
import "storage.js" as Storage

SettingsTab {
    id: tab

    /// The page (Page.qml).
    property var host
    property bool loading: false
    /// Storage.dupesView(), null until the first look.
    property var view: null

    function look() {
        if (!tab.host || !tab.host.ctx || tab.loading)
            return;
        tab.loading = true;
        tab.host.ctx.command.run("dupes", [], result => {
            tab.loading = false;
            if (!Logic.isCancelled(result))
                tab.view = Storage.dupesView(result);
        });
    }

    title: "Duplicates"
    iconName: "edit-copy"

    SettingsCard {
        title: "Files you have twice"
        iconName: "edit-copy"
        help: "Files of 1 MB or more that are exactly the same, in your home folder and on your other drives. crumBS never removes one by itself."
        wide: true
        Layout.fillWidth: true

        SettingRow {
            settingId: "duplicates"
            iconName: "edit-find"
            label: tab.view === null ? "Compare your files" : "Compare again"
            help: "Reads every file that could be a copy, so it can take a few minutes."
            highlight: tab.host ? tab.host.highlight : ""
            Layout.fillWidth: true

            QQC2.Button {
                text: "Look for duplicates"
                enabled: !tab.loading && !!tab.host && !tab.host.busy
                onClicked: tab.look()
            }
        }
        QQC2.ProgressBar {
            indeterminate: true
            visible: tab.loading
            Layout.fillWidth: true
        }
        UqLabel {
            text: tab.loading ? "Comparing your files. This can take a few minutes." : (tab.view ? tab.view.summary : "")
            visible: text !== ""
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        ErrorCard {
            title: "Couldn't look for duplicates"
            detail: tab.view ? tab.view.problem : ""
            visible: tab.view !== null && tab.view.problem !== ""
            Layout.fillWidth: true
        }
        SettingRow {
            iconName: "drive-harddisk"
            label: tab.view && tab.view.saves > 0 ? "Keep every file and free " + Logic.size(tab.view.saves) : "Keep every file, store each once"
            help: "The drive stores the content once for all copies. Each file stays where it is, and changing one doesn't change the others."
            visible: tab.view !== null && tab.view.shares
            Layout.fillWidth: true

            QQC2.Button {
                text: "Store all once…"
                enabled: !!tab.host && !tab.host.busy && !tab.loading
                onClicked: tab.host.write("dupes:all", "dupes-share-all", [], () => tab.look(), "section:dupes")
            }
        }
        Outcome {
            host: tab.host
            noteKey: "section:dupes"
            Layout.fillWidth: true
        }
        Repeater {
            model: tab.view ? tab.view.groups : []

            ColumnLayout {
                id: group
                required property var modelData
                spacing: 4
                Layout.topMargin: 8
                Layout.fillWidth: true

                RowLayout {
                    spacing: 12
                    Layout.fillWidth: true

                    UqLabel {
                        text: group.modelData.name
                        font.bold: true
                        elide: Text.ElideMiddle
                        Layout.fillWidth: true
                    }
                    UqLabel {
                        text: group.modelData.detail
                    }
                    QQC2.Button {
                        text: "Store once…"
                        visible: group.modelData.share !== ""
                        enabled: !!tab.host && !tab.host.busy
                        onClicked: tab.host.write(group.modelData.key, "dupes-share", [group.modelData.share], result => {
                            if (Storage.worked(result))
                                tab.view = Storage.withoutGroup(tab.view, group.modelData.key);
                        }, "section:dupes")
                    }
                }
                Repeater {
                    model: group.modelData.copies

                    RowLayout {
                        id: copy
                        required property var modelData
                        spacing: 12
                        Layout.leftMargin: 16
                        Layout.fillWidth: true

                        UqLabel {
                            text: copy.modelData.shown + (copy.modelData.shares ? " · stored once already" : "")
                            opacity: 0.7
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }
                        QQC2.Button {
                            text: "Show in folder"
                            onClicked: Qt.openUrlExternally(Space.folderUrl(copy.modelData.folder))
                        }
                        QQC2.Button {
                            text: "Move to trash…"
                            visible: copy.modelData.canTrash
                            enabled: !!tab.host && !tab.host.busy
                            onClicked: tab.host.write("dupes:" + copy.modelData.path, "dupes-trash", [copy.modelData.path, copy.modelData.keep], result => {
                                if (Storage.worked(result))
                                    tab.view = Storage.withoutCopy(tab.view, copy.modelData.path);
                            }, "section:dupes")
                        }
                    }
                }
            }
        }
    }
}
