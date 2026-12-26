import QtQuick
import QtQuick.Templates as T
import Crumbs

T.Switch {
    id: control

    implicitWidth: implicitIndicatorWidth + (control.text !== "" ? implicitContentWidth + spacing : 0)
    implicitHeight: Math.max(implicitIndicatorHeight, implicitContentHeight)
    spacing: 8
    hoverEnabled: true
    opacity: control.enabled ? 1 : 0.45

    indicator: Rectangle {
        implicitWidth: 40
        implicitHeight: 22
        y: (control.height - height) / 2
        radius: height / 2
        color: control.checked ? Theme.accent : Qt.alpha(Theme.text, 0.2)
        border.width: control.visualFocus ? 2 : 0
        border.color: Theme.text

        Rectangle {
            width: 16
            height: 16
            radius: 8
            y: 3
            x: control.visualPosition * (parent.width - width - 6) + 3
            color: control.checked ? Theme.accentText : Theme.bg
            Behavior on x {
                NumberAnimation { duration: Theme.motionFast }
            }
        }
    }
    contentItem: Text {
        textFormat: Text.PlainText
        leftPadding: control.indicator.width + control.spacing
        text: control.text
        visible: control.text !== ""
        color: Theme.text
        font.family: Theme.fontUi
        font.pointSize: Theme.bodySize
        verticalAlignment: Text.AlignVCenter
    }
}
