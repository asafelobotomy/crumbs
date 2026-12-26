// One entry of the sidebar: an icon and a tab's name; the open tab has uQ's look for a choice.
import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl as Impl

AbstractButton {
    id: nav

    property string iconName: ""
    property bool current: false
    /// A short reading on the right ("12 GB"), "" for none.
    property string badge: ""

    implicitHeight: Math.round(Theme.bodySize * 3.5)
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    Accessible.role: Accessible.PageTab
    Accessible.name: nav.text
    Accessible.description: nav.badge
    Keys.onReturnPressed: nav.click()
    Keys.onEnterPressed: nav.click()

    background: UqPick {
        selected: nav.current
        hovered: nav.hovered
        focused: nav.visualFocus
    }
    contentItem: Item {
        Row {
            anchors.left: parent.left
            anchors.leftMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            spacing: 12

            Impl.IconImage {
                anchors.verticalCenter: parent.verticalCenter
                source: Qt.resolvedUrl("../icons/" + nav.iconName + ".svg")
                sourceSize: Qt.size(20, 20)
                color: nav.current ? Theme.selectText : Theme.text
            }
            Label {
                textFormat: Text.PlainText
                anchors.verticalCenter: parent.verticalCenter
                text: nav.text
                color: nav.current ? Theme.selectText : Theme.text
                font.weight: nav.current ? Font.DemiBold : Font.Normal
            }
        }
        Label {
            textFormat: Text.PlainText
            anchors.right: parent.right
            anchors.rightMargin: 12
            anchors.verticalCenter: parent.verticalCenter
            visible: nav.badge !== ""
            text: nav.badge
            color: nav.current ? Theme.selectText : Theme.textMuted
            font.pointSize: Theme.smallSize
        }
    }
}
