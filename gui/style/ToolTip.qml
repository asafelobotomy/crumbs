import QtQuick
import QtQuick.Templates as T
import Crumbs

T.ToolTip {
    id: control

    x: parent ? (parent.width - implicitWidth) / 2 : 0
    y: -implicitHeight - 6
    implicitWidth: Math.min(360, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: implicitContentHeight + topPadding + bottomPadding
    margins: 6
    padding: 8
    closePolicy: T.Popup.CloseOnEscape | T.Popup.CloseOnPressOutsideParent | T.Popup.CloseOnReleaseOutsideParent

    contentItem: Text {
        textFormat: Text.PlainText
        text: control.text
        color: Theme.text
        wrapMode: Text.Wrap
        font.family: Theme.fontUi
        font.pointSize: Theme.smallSize
    }
    background: Rectangle {
        radius: Theme.radiusControl
        color: Theme.overlay
        border.width: 1
        border.color: Theme.line
    }
}
