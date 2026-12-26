import QtQuick
import QtQuick.Templates as T
import QtQuick.Controls.impl as Impl
import Crumbs

T.ToolButton {
    id: control

    implicitWidth: Math.max(implicitBackgroundWidth, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight, implicitContentHeight + topPadding + bottomPadding)
    padding: 6
    spacing: 6
    hoverEnabled: true
    opacity: control.enabled ? 1 : 0.45
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize
    icon.width: 16
    icon.height: 16
    icon.color: control.checked ? Theme.accent : Theme.text

    contentItem: Impl.IconLabel {
        spacing: control.spacing
        display: control.display
        icon: control.icon
        text: control.text
        font: control.font
        color: control.checked ? Theme.accent : Theme.text
    }
    background: Rectangle {
        implicitWidth: Math.round(Theme.bodySize * 2.8)
        implicitHeight: Math.round(Theme.bodySize * 2.8)
        radius: Theme.radiusControl
        color: control.down ? Qt.alpha(Theme.text, 0.16) : (control.hovered || control.checked ? Theme.hover : "transparent")
        border.width: control.visualFocus ? 2 : 0
        border.color: Theme.accent
    }
}
