import QtQuick
import QtQuick.Templates as T
import Crumbs

T.Dialog {
    id: control

    implicitWidth: Math.max(implicitBackgroundWidth, implicitContentWidth + leftPadding + rightPadding, implicitHeaderWidth, implicitFooterWidth)
    implicitHeight: Math.max(implicitBackgroundHeight, implicitContentHeight + topPadding + bottomPadding
                             + (implicitHeaderHeight > 0 ? implicitHeaderHeight + spacing : 0)
                             + (implicitFooterHeight > 0 ? implicitFooterHeight + spacing : 0))
    padding: Theme.pad

    background: Rectangle {
        radius: Theme.radius
        color: Theme.surface
        border.width: 1
        border.color: Theme.line
    }
    header: Text {
        textFormat: Text.PlainText
        visible: control.title !== ""
        text: control.title
        color: Theme.text
        elide: Text.ElideRight
        padding: Theme.pad
        bottomPadding: 0
        font.family: Theme.fontUi
        font.pointSize: Theme.bodySize + 2
        font.bold: true
    }
    T.Overlay.modal: Rectangle {
        color: Qt.alpha("#000000", 0.45)
    }
}
