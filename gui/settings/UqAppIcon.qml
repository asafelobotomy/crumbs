// An app's icon from the icon theme, by plain name, or a rounded tile with the app's first letter
// when the theme has no such icon.
import QtQuick
import Crumbs

Item {
    id: icon

    property string name: ""
    property string label: ""
    property int size: 32
    readonly property bool plainName: /^[A-Za-z0-9_+-][A-Za-z0-9._+-]{0,127}$/.test(icon.name)
    readonly property bool found: icon.plainName && themed.found

    implicitWidth: icon.size
    implicitHeight: icon.size
    Accessible.role: Accessible.Graphic
    Accessible.name: icon.label

    ThemeIcon {
        id: themed
        anchors.fill: parent
        name: icon.plainName ? icon.name : ""
        size: icon.size
        tinted: false
    }
    Rectangle {
        anchors.fill: parent
        visible: !icon.found
        radius: Math.round(width * 0.22)
        color: Theme.accent

        UqLabel {
            anchors.centerIn: parent
            text: icon.label.length > 0 ? icon.label.charAt(0).toUpperCase() : "?"
            color: Theme.accentText
            font.bold: true
            font.pixelSize: Math.round(icon.height * 0.45)
            Accessible.ignored: true
        }
    }
}
