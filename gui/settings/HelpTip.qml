// A "?" that explains a card or a row when the pointer or the keyboard is on it.
import QtQuick
import QtQuick.Controls as QQC2
import Crumbs

QQC2.AbstractButton {
    id: help

    property string tip: ""

    visible: help.tip !== ""
    implicitWidth: Math.round(Theme.bodySize * 1.9)
    implicitHeight: implicitWidth
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    Accessible.name: "Help"
    Accessible.description: help.tip
    QQC2.ToolTip.visible: help.tip !== "" && (help.hovered || help.visualFocus)
    QQC2.ToolTip.delay: 300
    QQC2.ToolTip.text: help.tip

    background: Rectangle {
        radius: width / 2
        color: help.hovered ? Theme.hover : "transparent"
        border.width: 1
        border.color: help.visualFocus ? Theme.accent : Theme.line
    }
    contentItem: UqLabel {
        text: "?"
        color: Theme.textMuted
        font.pointSize: Theme.smallSize
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        Accessible.ignored: true
    }
}
