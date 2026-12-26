import QtQuick
import QtQuick.Templates as T
import Crumbs

T.Popup {
    implicitWidth: Math.max(implicitBackgroundWidth, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight, implicitContentHeight + topPadding + bottomPadding)
    padding: 12

    background: Rectangle {
        radius: Theme.radius
        color: Theme.surface
        border.width: 1
        border.color: Theme.line
    }
    T.Overlay.modal: Rectangle {
        color: Qt.alpha("#000000", 0.45)
    }
    T.Overlay.modeless: Rectangle {
        color: "transparent"
    }
}
