// org.uq.settings' UqLabel for crumBS's window: the only text item of the page's sections, plain
// text always (a file's name is never read as markup).
import QtQuick
import QtQuick.Controls as QQC2
import Crumbs

QQC2.Label {
    property bool highlighted: false

    textFormat: Text.PlainText
    color: highlighted ? Theme.accentText : Theme.text
    Accessible.name: text
}
