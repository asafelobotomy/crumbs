// An icon of the desktop's icon theme by name; nothing (and no room taken) when the theme has no
// such icon. `tinted` draws it in the text colour: the small icons of cards and rows are
// one-colour pictures, and a theme made for light windows would draw them dark on dark.
import QtQuick
import QtQuick.Controls.impl as Impl
import Crumbs

Impl.IconImage {
    id: icon

    property int size: Theme.iconSize
    property bool tinted: true
    readonly property bool found: icon.status === Image.Ready && icon.implicitWidth > 1

    visible: icon.name !== "" && icon.found
    width: icon.size
    height: icon.size
    sourceSize: Qt.size(icon.size, icon.size)
    source: icon.name !== "" ? "image://themeicon/" + icon.name : ""
    color: icon.tinted ? Theme.text : "transparent"
    Accessible.ignored: true
}
