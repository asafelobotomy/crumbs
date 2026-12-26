// A group of related things on a tab: an icon and a short title over its rows, on a raised
// surface. In a wide card its plain rows (SettingRow) go two to a line while there is room;
// anything else spans the whole width.
import QtQuick
import QtQuick.Layouts
import Crumbs

Rectangle {
    id: card

    property string title: ""
    property string iconName: ""
    property string help: ""
    property bool wide: false
    property alias actions: actionsRow.data
    default property alias content: body.data
    readonly property bool isSettingsCard: true

    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    implicitWidth: Math.max(body.implicitWidth, head.implicitWidth) + Theme.pad * 2
    implicitHeight: col.implicitHeight + Theme.pad * 1.6
    radius: Theme.radius
    color: Theme.surface
    border.width: 1
    border.color: Theme.line
    Accessible.role: Accessible.Grouping
    Accessible.name: card.title

    ColumnLayout {
        id: col
        anchors.fill: parent
        anchors.leftMargin: Theme.pad
        anchors.rightMargin: Theme.pad
        anchors.topMargin: Theme.pad * 0.8
        anchors.bottomMargin: Theme.pad * 0.8
        spacing: Theme.gap

        RowLayout {
            id: head
            visible: card.title !== "" || actionsRow.children.length > 0
            spacing: Theme.gap
            Layout.fillWidth: true
            Layout.minimumHeight: Math.round(Theme.bodySize * 2.6)

            ThemeIcon {
                name: card.iconName
            }
            UqLabel {
                text: card.title
                font.bold: true
                font.pointSize: Theme.bodySize + 1
                elide: Text.ElideRight
                Accessible.role: Accessible.Heading
                Layout.fillWidth: true
            }
            HelpTip {
                tip: card.help
            }
            RowLayout {
                id: actionsRow
                visible: actionsRow.children.length > 0
                spacing: Theme.gap
            }
        }
        Rectangle {
            visible: head.visible && card.title !== ""
            implicitHeight: 1
            color: Theme.line
            Layout.fillWidth: true
            Layout.bottomMargin: 2
        }
        GridLayout {
            id: body
            readonly property int rowColumns: card.wide && card.width > Theme.bodySize * 80 ? 2 : 1
            columns: body.rowColumns
            columnSpacing: Theme.pad
            rowSpacing: Theme.gap
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop

            function arrange() {
                for (let i = 0; i < body.children.length; i++) {
                    const c = body.children[i];
                    if (!c || c.Layout === undefined)
                        continue;
                    c.Layout.columnSpan = c.isSettingRow === true ? 1 : body.rowColumns;
                }
            }
            onChildrenChanged: Qt.callLater(body.arrange)
            onRowColumnsChanged: Qt.callLater(body.arrange)
            Component.onCompleted: body.arrange()
        }
    }
}
