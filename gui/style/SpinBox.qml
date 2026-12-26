import QtQuick
import QtQuick.Templates as T
import Crumbs

T.SpinBox {
    id: control

    implicitWidth: Math.round(Theme.bodySize * 11)
    implicitHeight: Math.round(Theme.bodySize * 3)
    leftPadding: down.indicator.width
    rightPadding: up.indicator.width
    editable: true
    opacity: control.enabled ? 1 : 0.45
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize

    validator: IntValidator {
        bottom: Math.min(control.from, control.to)
        top: Math.max(control.from, control.to)
    }
    contentItem: TextInput {
        text: control.displayText
        font: control.font
        color: Theme.text
        selectionColor: Theme.accent
        selectedTextColor: Theme.accentText
        horizontalAlignment: Qt.AlignHCenter
        verticalAlignment: Qt.AlignVCenter
        readOnly: !control.editable
        validator: control.validator
        inputMethodHints: control.inputMethodHints
    }
    up.indicator: Rectangle {
        x: control.width - width
        width: control.height
        height: control.height
        radius: Theme.radiusControl
        color: control.up.pressed ? Qt.alpha(Theme.text, 0.16) : (control.up.hovered ? Theme.hover : "transparent")

        Text {
            textFormat: Text.PlainText
            anchors.centerIn: parent
            text: "+"
            color: Theme.text
            font.pointSize: Theme.bodySize + 2
        }
    }
    down.indicator: Rectangle {
        width: control.height
        height: control.height
        radius: Theme.radiusControl
        color: control.down.pressed ? Qt.alpha(Theme.text, 0.16) : (control.down.hovered ? Theme.hover : "transparent")

        Text {
            textFormat: Text.PlainText
            anchors.centerIn: parent
            text: "−"
            color: Theme.text
            font.pointSize: Theme.bodySize + 2
        }
    }
    background: Rectangle {
        radius: Theme.radiusControl
        color: Qt.alpha(Theme.text, Theme.dark ? 0.06 : 0.04)
        border.width: control.activeFocus ? 2 : 1
        border.color: control.activeFocus ? Theme.accent : Qt.alpha(Theme.text, 0.3)
    }
}
