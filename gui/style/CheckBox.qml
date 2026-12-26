import QtQuick
import QtQuick.Templates as T
import Crumbs

T.CheckBox {
    id: control

    implicitWidth: implicitIndicatorWidth + (control.text !== "" ? implicitContentWidth + spacing : 0)
    implicitHeight: Math.max(implicitIndicatorHeight, implicitContentHeight)
    spacing: 8
    hoverEnabled: true
    opacity: control.enabled ? 1 : 0.45

    indicator: Rectangle {
        implicitWidth: 20
        implicitHeight: 20
        y: (control.height - height) / 2
        radius: 5
        color: control.checked ? Theme.accent : "transparent"
        border.width: control.visualFocus ? 2 : 1
        border.color: control.visualFocus ? Theme.text : (control.checked ? Theme.accent : Qt.alpha(Theme.text, 0.5))

        Text {
            textFormat: Text.PlainText
            anchors.centerIn: parent
            visible: control.checked
            text: "✓"
            color: Theme.accentText
            font.pixelSize: 14
            font.bold: true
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
