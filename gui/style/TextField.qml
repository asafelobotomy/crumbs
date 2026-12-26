import QtQuick
import QtQuick.Templates as T
import Crumbs

T.TextField {
    id: control

    implicitWidth: Math.max(160, contentWidth + leftPadding + rightPadding)
    implicitHeight: Math.round(Theme.bodySize * 3)
    leftPadding: 10
    rightPadding: 10
    color: Theme.text
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentText
    placeholderTextColor: Theme.textMuted
    verticalAlignment: TextInput.AlignVCenter
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize
    opacity: control.enabled ? 1 : 0.45

    Text {
        textFormat: Text.PlainText
        x: control.leftPadding
        width: control.width - control.leftPadding - control.rightPadding
        height: control.height
        visible: control.text === "" && control.preeditText === ""
        text: control.placeholderText
        color: control.placeholderTextColor
        font: control.font
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
    }
    background: Rectangle {
        radius: Theme.radiusControl
        color: Qt.alpha(Theme.text, Theme.dark ? 0.06 : 0.04)
        border.width: control.activeFocus ? 2 : 1
        border.color: control.activeFocus ? Theme.accent : Qt.alpha(Theme.text, 0.3)
    }
}
