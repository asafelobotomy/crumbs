// uq-qml 1.2.0
// A drop-down in uQ's look: closed, a quiet field with a chevron; open, a card whose rows are
// UqMenuItems (the choice in effect solid, the one under the pointer or the keyboard seen
// through), below the field or above it when the window ends first. Its box (background,
// contentItem) can still be set where it is used. Needs UqMenuItem.qml and UqScrollBar.qml beside it.
import QtQuick
import QtQuick.Controls

ComboBox {
    id: combo
    implicitHeight: 34
    hoverEnabled: true
    font.family: Theme.fontUi
    font.pointSize: Theme.bodySize
    opacity: enabled ? 1 : 0.45
    leftPadding: 10
    rightPadding: 34

    background: Rectangle {
        radius: Theme.radiusControl
        color: Theme.surfaceAlt
        border.color: combo.visualFocus || combo.popup.visible ? Theme.accent : Qt.alpha(Theme.border, 0.7)
        border.width: combo.visualFocus ? 2 : 1
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: Theme.text
            opacity: combo.down ? 0.14 : combo.hovered ? 0.06 : 0
            Behavior on opacity { NumberAnimation { duration: Theme.motionFast } }
        }
    }
    contentItem: Text {
        textFormat: Text.PlainText
        text: combo.displayText
        color: Theme.text
        font: combo.font
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
    }
    indicator: Text {
        textFormat: Text.PlainText
        x: combo.width - width - 12
        anchors.verticalCenter: parent.verticalCenter
        text: "⌄"
        color: Theme.textMuted
        font.family: Theme.fontUi
        font.pointSize: Theme.bodySize + 2
        rotation: combo.popup.visible ? 180 : 0
        Behavior on rotation { NumberAnimation { duration: Theme.motionFast } }
    }
    delegate: UqMenuItem {
        required property int index
        width: ListView.view ? ListView.view.width - (listBar.visible ? Theme.scrollRoom : 0) : implicitWidth
        implicitWidth: combo.width
        text: combo.textAt(index)
        current: combo.currentIndex === index
        highlighted: combo.highlightedIndex === index
    }
    popup: Popup {
        // Below the field (above it when the window ends first), as wide, and never covering the
        // label beside it.
        readonly property bool above: combo.Window.window !== null
                                      && combo.mapToItem(null, 0, combo.height).y + implicitHeight + 8 > combo.Window.height
        y: above ? -implicitHeight - 4 : combo.height + 4
        margins: 4
        width: Math.max(combo.width, 150)
        implicitHeight: Math.min(list.contentHeight + topPadding + bottomPadding, 360)
        padding: 4
        background: Rectangle {
            radius: Theme.radius
            color: Theme.surface
            border.color: Qt.alpha(Theme.border, 0.7)
        }
        contentItem: ListView {
            id: list
            clip: true
            implicitHeight: contentHeight
            model: combo.popup.visible ? combo.delegateModel : null
            currentIndex: combo.highlightedIndex
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: UqScrollBar { id: listBar }
        }
    }
}
