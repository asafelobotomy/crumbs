// uq-qml 1.2.0
// A menu or drop-down entry that marks a choice as uQ does (UqPick): the entry under the pointer
// or the keyboard is seen through; the one in effect (`current`, or a checked entry) is solid.
// `keys` shows a shortcut on the right ("Ctrl+S"); a submenu gets "›". Vendor it unchanged next
// to your Theme.qml (a UqThemeBase) and UqPick.qml, in the same QML module.
import QtQuick
import QtQuick.Controls

MenuItem {
    id: item
    property bool current: checkable && checked
    property string keys: ""

    implicitHeight: 30
    leftPadding: 12
    rightPadding: 12
    indicator: null
    arrow: null
    background: UqPick {
        selected: item.current
        hovered: item.highlighted
        usable: item.enabled
    }
    contentItem: Row {
        spacing: 8
        opacity: item.enabled ? 1 : 0.45
        Label {
            textFormat: Text.PlainText
            width: parent.width - (more.visible ? more.width + parent.spacing : 0)
            height: parent.height
            text: item.text
            color: item.current ? Theme.selectText : Theme.text
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
        }
        Label {
            textFormat: Text.PlainText
            id: more
            visible: !!item.subMenu || item.keys !== ""
            height: parent.height
            text: item.subMenu ? "›" : item.keys
            color: item.current ? Theme.selectText : Theme.textMuted
            font.pointSize: item.subMenu ? Theme.bodySize : Theme.smallSize
            verticalAlignment: Text.AlignVCenter
        }
    }
}
