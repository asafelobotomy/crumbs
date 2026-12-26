// Every button of the window: a quiet rounded surface; `highlighted` fills it with the accent,
// `flat` leaves only its text until the pointer is on it.
import QtQuick
import QtQuick.Templates as T
import QtQuick.Controls.impl as Impl
import Crumbs

T.Button {
    id: control

    readonly property color fg: control.highlighted ? Theme.accentText : (control.flat ? Theme.accent : Theme.text)

    implicitWidth: Math.max(implicitBackgroundWidth + leftInset + rightInset, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight + topInset + bottomInset, implicitContentHeight + topPadding + bottomPadding)
    leftPadding: control.flat ? 8 : 14
    rightPadding: control.flat ? 8 : 14
    topPadding: 6
    bottomPadding: 6
    spacing: 6
    hoverEnabled: true
    opacity: control.enabled ? 1 : 0.45
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize
    icon.width: 16
    icon.height: 16
    icon.color: control.fg
    Keys.onReturnPressed: control.click()
    Keys.onEnterPressed: control.click()

    contentItem: Impl.IconLabel {
        spacing: control.spacing
        mirrored: control.mirrored
        display: control.display
        icon: control.icon
        text: control.text
        font: control.font
        color: control.fg
    }
    background: Rectangle {
        implicitWidth: 64
        implicitHeight: Math.round(Theme.bodySize * 3)
        radius: Theme.radiusControl
        color: control.highlighted ? Theme.accent : (control.flat ? "transparent" : Theme.surfaceAlt)
        border.width: control.visualFocus ? 2 : (control.flat || control.highlighted ? 0 : 1)
        border.color: control.visualFocus ? (control.highlighted ? Theme.text : Theme.accent) : Theme.line

        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: control.fg
            opacity: control.down ? 0.18 : (control.hovered ? 0.08 : 0)
        }
    }
}
