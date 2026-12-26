import QtQuick
import QtQuick.Templates as T
import Crumbs

T.Frame {
    implicitWidth: Math.max(implicitBackgroundWidth, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight, implicitContentHeight + topPadding + bottomPadding)
    padding: 12

    background: Rectangle {
        radius: Theme.radiusControl
        color: Qt.alpha(Theme.text, Theme.dark ? 0.035 : 0.03)
        border.width: 1
        border.color: Theme.line
    }
}
