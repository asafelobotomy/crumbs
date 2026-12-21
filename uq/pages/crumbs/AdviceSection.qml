// Space crumBS sees but leaves to you or another app: `advice`, read once the overview is on
// screen and again on Refresh. Nothing here is cleaned by crumBS.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space

ColumnLayout {
    id: section

    /// The page (Page.qml).
    property var host
    property bool loading: false
    property bool loaded: false
    property var view: ({ rows: [], problem: "" })

    function refresh() {
        if (!section.host || !section.host.ctx || section.loading)
            return;
        section.loading = true;
        section.host.ctx.command.run("advice", [], result => {
            section.loading = false;
            if (Logic.isCancelled(result))
                return;
            section.loaded = true;
            section.view = Space.adviceView(result);
        });
    }

    spacing: 14

    QQC2.ProgressBar {
        indeterminate: true
        visible: section.loading && !section.loaded
        Layout.fillWidth: true
    }
    ErrorCard {
        title: "Couldn't look for more"
        detail: section.view.problem
        visible: section.view.problem !== ""
        Layout.fillWidth: true
    }
    Repeater {
        model: section.view.rows

        RowLayout {
            id: entry
            required property var modelData
            spacing: 12
            Layout.fillWidth: true

            ColumnLayout {
                spacing: 2
                Layout.fillWidth: true

                UqLabel {
                    text: entry.modelData.title
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: entry.modelData.detail
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: entry.modelData.command !== "" ? "In a terminal: " + entry.modelData.command : entry.modelData.where
                    visible: text !== ""
                    opacity: 0.7
                    font.pixelSize: 12
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
            }
            UqLabel {
                text: entry.modelData.sizeText
                visible: text !== ""
            }
            QQC2.Button {
                text: "Show in folder"
                visible: entry.modelData.folder !== ""
                onClicked: Qt.openUrlExternally(Space.folderUrl(entry.modelData.folder))
            }
        }
    }
}
