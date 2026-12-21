// How full each drive is, as a bar: `drives`, a quick read, when the page opens and after every
// cleanup. A drive that is low on space is marked.
import QtQuick
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space

ColumnLayout {
    id: section

    /// The page (Page.qml).
    property var host
    property var view: ({ rows: [], problem: "" })

    function refresh() {
        if (!section.host || !section.host.ctx)
            return;
        section.host.ctx.command.run("drives", [], result => {
            if (!Logic.isCancelled(result))
                section.view = Space.drivesView(result);
        });
    }

    spacing: 14

    ErrorCard {
        title: "Couldn't read the drives"
        detail: section.view.problem
        visible: section.view.problem !== ""
        Layout.fillWidth: true
    }
    Repeater {
        model: section.view.rows

        ColumnLayout {
            id: drive
            required property var modelData
            readonly property color tint: section.host ? (drive.modelData.low ? section.host.errorColor() : section.host.accentColor()) : "steelblue"
            spacing: 4
            Layout.fillWidth: true

            RowLayout {
                spacing: 12
                Layout.fillWidth: true

                UqLabel {
                    text: drive.modelData.name
                    font.bold: true
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: (drive.modelData.low ? "Almost full: " : "") + drive.modelData.freeText
                }
            }
            Item {
                implicitHeight: 8
                Accessible.role: Accessible.ProgressBar
                Accessible.name: drive.modelData.name + ", " + drive.modelData.text
                Layout.fillWidth: true

                Rectangle {
                    anchors.fill: parent
                    radius: 4
                    opacity: 0.2
                    color: drive.tint
                }
                Rectangle {
                    width: Math.max(8, parent.width * drive.modelData.part)
                    height: parent.height
                    radius: 4
                    color: drive.tint
                }
            }
            UqLabel {
                text: [drive.modelData.text, drive.modelData.mount].join(" · ")
                opacity: 0.7
                font.pixelSize: 12
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
        }
    }
}
