// A card for something that failed: a title and the error text, both plain, and a "Copy to
// clipboard" button that copies both.
import QtQuick
import QtQuick.Layouts
import Crumbs

Rectangle {
    id: card

    property string title
    property string detail
    readonly property string copyText: [card.title, card.detail].filter(s => s && s !== "").join("\n")

    implicitWidth: 360
    implicitHeight: row.implicitHeight + Theme.padSmall * 2
    radius: Theme.radiusControl
    color: Qt.alpha(Theme.error, 0.12)
    border.width: 1
    border.color: Theme.error
    Accessible.role: Accessible.AlertMessage
    Accessible.name: card.title
    Accessible.description: card.detail

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: Theme.padSmall
        spacing: Theme.gap

        ColumnLayout {
            spacing: 2
            Layout.fillWidth: true

            UqLabel {
                text: card.title
                font.bold: true
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            UqLabel {
                text: card.detail
                visible: text !== ""
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
        }
        UqCopy {
            copyText: card.copyText
            Layout.alignment: Qt.AlignTop
        }
    }
}
