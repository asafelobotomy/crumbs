// uq-copy 1.0.0
// A line saying what failed, in the error colour and as plain text, with UqCopy beside it that
// copies the whole line (or `copyText`). Takes a Label's place in a layout:
//
//     UqErrorLine { visible: store.problem !== ""; text: store.problem; Layout.fillWidth: true }
//
// A line that is only sometimes an error sets `color` and `copyText` (empty hides the button):
//
//     UqErrorLine { text: store.note; color: store.failed ? Theme.error : Theme.text
//                   copyText: store.failed ? store.note : "" }
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

RowLayout {
    id: line

    property alias text: label.text
    property alias color: label.color
    property alias wrapMode: label.wrapMode
    property alias font: label.font
    property alias label: label
    // What the copy button copies: the line itself unless set; "" hides the button.
    property string copyText: label.text

    spacing: Math.round(Theme.bodySize / 2)

    Accessible.role: Accessible.AlertMessage
    Accessible.name: label.text

    Label {
        id: label
        color: Theme.error
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        Layout.alignment: Qt.AlignVCenter
    }
    UqCopy {
        objectName: "errorCopy"
        copyText: line.copyText
        Layout.alignment: Qt.AlignTop
    }
}
