import QtQuick
import QtQuick.Templates as T
import QtQuick.Controls.impl as Impl
import Crumbs

T.ItemDelegate {
    id: control

    implicitWidth: Math.max(implicitBackgroundWidth, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight, implicitContentHeight + topPadding + bottomPadding)
    padding: 8
    spacing: 8
    hoverEnabled: true
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize
    icon.width: 16
    icon.height: 16
    icon.color: control.highlighted ? Theme.accentText : Theme.text

    contentItem: Impl.IconLabel {
        spacing: control.spacing
        display: control.display
        alignment: Qt.AlignLeft
        icon: control.icon
        text: control.text
        font: control.font
        color: control.highlighted ? Theme.accentText : Theme.text
    }
    background: Rectangle {
        implicitHeight: Math.round(Theme.bodySize * 3)
        radius: Theme.radiusControl
        color: control.highlighted ? Theme.accent : (control.down ? Qt.alpha(Theme.text, 0.16) : (control.hovered || control.visualFocus ? Theme.hover : "transparent"))
    }
}
