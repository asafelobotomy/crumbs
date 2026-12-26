// One way of freeing space on the dashboard: its icon and name, what it found (or what it is
// for, before it has looked), and a click, Return or Space opens its tab.
import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl as Impl
import QtQuick.Layouts
import org.uq.settings

AbstractButton {
    id: tile

    property string iconName: ""
    /// What it found: "12.3 GB", "4 leftovers". "" before it has looked.
    property string reading: ""
    /// What it is for.
    property string about: ""
    property bool looking: false

    implicitHeight: Math.round(Theme.bodySize * 8.6)
    implicitWidth: Theme.bodySize * 26
    hoverEnabled: true
    focusPolicy: Qt.TabFocus
    Accessible.role: Accessible.Button
    Accessible.name: tile.text
    Accessible.description: [tile.reading, tile.about].filter(t => t !== "").join(". ")
    Keys.onReturnPressed: tile.click()
    Keys.onEnterPressed: tile.click()

    background: Rectangle {
        radius: Theme.radius
        color: tile.down ? Qt.tint(Theme.surface, Theme.hoverFill) : (tile.hovered ? Qt.tint(Theme.surface, Theme.hover) : Theme.surface)
        border.width: tile.visualFocus ? 2 : 1
        border.color: tile.visualFocus ? Theme.accent : (tile.hovered ? Theme.hoverFrame : Theme.line)
    }
    contentItem: RowLayout {
        spacing: Theme.pad * 0.7

        Rectangle {
            implicitWidth: Math.round(Theme.bodySize * 3.6)
            implicitHeight: implicitWidth
            radius: Theme.radiusControl
            color: Qt.alpha(Theme.accent, 0.16)
            Layout.leftMargin: Theme.pad * 0.7
            Layout.alignment: Qt.AlignVCenter

            Impl.IconImage {
                anchors.centerIn: parent
                source: Qt.resolvedUrl("../icons/" + tile.iconName + ".svg")
                sourceSize: Qt.size(22, 22)
                color: Theme.accent
            }
        }
        ColumnLayout {
            spacing: 1
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter

            UqLabel {
                text: tile.text
                color: Theme.textMuted
                font.pointSize: Theme.smallSize
                elide: Text.ElideRight
                Layout.fillWidth: true
                Accessible.ignored: true
            }
            UqLabel {
                text: tile.looking ? "Looking…" : (tile.reading !== "" ? tile.reading : "Open to look")
                font.bold: true
                font.pointSize: Theme.bodySize + 2
                elide: Text.ElideRight
                Layout.fillWidth: true
                Accessible.ignored: true
            }
            UqLabel {
                text: tile.about
                color: Theme.textMuted
                font.pointSize: Theme.smallSize
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Layout.fillWidth: true
                Accessible.ignored: true
            }
        }
        Impl.IconImage {
            source: Qt.resolvedUrl("../icons/chevron.svg")
            sourceSize: Qt.size(18, 18)
            color: Theme.textMuted
            Layout.rightMargin: Theme.pad * 0.5
            Layout.alignment: Qt.AlignVCenter
        }
    }
}
