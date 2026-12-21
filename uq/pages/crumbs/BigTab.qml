// Big files: the biggest files in the home folder and on the other drives, read (`big`) when the
// tab is first shown. crumBS never picks one; one in the home folder can go to the trash.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space

SettingsTab {
    id: tab

    /// The page (Page.qml).
    property var host
    property bool loading: false
    property bool loaded: false
    property bool again: false
    property var view: ({ rows: [], summary: "", problem: "" })

    function refresh() {
        if (!tab.host || !tab.host.ctx)
            return;
        if (tab.loading) {
            tab.again = true;
            return;
        }
        tab.loading = true;
        tab.host.ctx.command.run("big", [String(Space.UNUSED[Math.max(0, unused.currentIndex)].days)], result => {
            tab.loading = false;
            if (!Logic.isCancelled(result)) {
                tab.loaded = true;
                tab.view = Space.bigView(result);
            }
            if (tab.again) {
                tab.again = false;
                tab.refresh();
            }
        });
    }

    function autoload() {
        if (tab.visible && !tab.loaded && !tab.loading)
            tab.refresh();
    }

    title: "Big files"
    iconName: "folder-documents"
    onVisibleChanged: tab.autoload()

    Connections {
        target: tab.host
        function onCtxChanged() {
            tab.autoload();
        }
    }

    SettingsCard {
        title: "Your biggest files"
        iconName: "folder-documents"
        help: "Files of 100 MB or more in your home folder and on your other drives. crumBS never removes one by itself."
        wide: true
        Layout.fillWidth: true

        SettingRow {
            settingId: "big-files"
            iconName: "chronometer"
            label: "Not opened for"
            highlight: tab.host ? tab.host.highlight : ""
            Layout.fillWidth: true

            UqComboBox {
                id: unused
                model: Space.UNUSED.map(u => u.text)
                Accessible.name: "Not opened for"
                onActivated: tab.refresh()
            }
            QQC2.Button {
                text: "Refresh"
                enabled: !tab.loading
                onClicked: tab.refresh()
            }
        }
        QQC2.ProgressBar {
            indeterminate: true
            visible: tab.loading
            Layout.fillWidth: true
        }
        UqLabel {
            text: tab.loaded ? tab.view.summary : "Looking through your files. This can take a minute on a big disk."
            visible: text !== ""
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        ErrorCard {
            title: "Couldn't look for big files"
            detail: tab.view.problem
            visible: tab.view.problem !== ""
            Layout.fillWidth: true
        }
        Outcome {
            host: tab.host
            noteKey: "section:big"
            Layout.fillWidth: true
        }
        Repeater {
            model: tab.view.rows

            RowLayout {
                id: file
                required property var modelData
                spacing: 12
                Layout.topMargin: 6
                Layout.fillWidth: true

                ColumnLayout {
                    spacing: 0
                    Layout.fillWidth: true

                    UqLabel {
                        text: file.modelData.name
                        elide: Text.ElideMiddle
                        Layout.fillWidth: true
                    }
                    UqLabel {
                        text: file.modelData.detail
                        opacity: 0.7
                        font.pixelSize: 12
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
                UqLabel {
                    text: file.modelData.sizeText
                }
                QQC2.Button {
                    text: "Show in folder"
                    onClicked: Qt.openUrlExternally(Space.folderUrl(file.modelData.folder))
                }
                QQC2.Button {
                    text: "Move to trash…"
                    visible: file.modelData.path !== null
                    enabled: !!tab.host && !tab.host.busy
                    onClicked: tab.host.write(file.modelData.key, "big-trash", [file.modelData.path], () => tab.refresh(), "section:big")
                }
            }
        }
    }
}
