// What is in one category, biggest first, each with its size and why crumBS holds it back; a
// file or folder of yours can be cleaned up on its own.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "overview.js" as Overview

ColumnLayout {
    id: list

    /// The page (Page.qml).
    property var host
    /// One entry of Logic.categories().
    property var item
    /// Called when a cleanup finished: the section reads its space again.
    property var after
    readonly property var view: Overview.itemRows(list.item ? list.item.category : "", list.item ? list.item.list : [])

    spacing: 6

    Repeater {
        model: list.view.rows

        ColumnLayout {
            id: entry
            required property var modelData
            readonly property string key: "item:" + (entry.modelData.path || entry.modelData.name)
            spacing: 2
            Layout.fillWidth: true

            RowLayout {
                spacing: 12
                Layout.fillWidth: true

                ColumnLayout {
                    spacing: 0
                    Layout.fillWidth: true

                    UqLabel {
                        text: entry.modelData.name
                        elide: Text.ElideMiddle
                        Layout.fillWidth: true
                    }
                    UqLabel {
                        text: [entry.modelData.where, entry.modelData.note].filter(t => t !== "" && t !== entry.modelData.name).join(" · ")
                        visible: text !== ""
                        opacity: 0.7
                        font.pixelSize: 12
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                }
                UqLabel {
                    text: entry.modelData.sizeText
                }
                QQC2.Button {
                    text: entry.modelData.command === "item-trash" ? "Move to trash…" : "Delete…"
                    visible: entry.modelData.command !== null
                    enabled: !!list.host && !list.host.busy
                    onClicked: list.host.write(entry.key, entry.modelData.command, [entry.modelData.target, list.item.category], list.after)
                }
            }
            Outcome {
                host: list.host
                noteKey: entry.key
                Layout.fillWidth: true
            }
        }
    }
    UqLabel {
        text: list.view.more
        visible: text !== ""
        opacity: 0.7
    }
}
