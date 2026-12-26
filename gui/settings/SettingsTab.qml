// One tab of the window: its title, then its cards in a column that scrolls, never wider than is
// comfortable to read.
import QtQuick
import QtQuick.Layouts
import Crumbs

Item {
    id: tab

    property string title: ""
    property string iconName: ""
    /// A line under the title: what this tab is for.
    property string summary: ""
    property bool available: true
    readonly property bool isSettingsTab: true
    property var activateHook: null
    property int markedRows: 0
    /// Buttons beside the title.
    property alias headerItems: headerRow.data
    default property alias content: grid.data
    readonly property int columns: 1

    function activate() {
        if (tab.activateHook)
            tab.activateHook(tab);
    }

    UqScrollView {
        id: scroll
        anchors.fill: parent
        contentWidth: availableWidth
        clip: true

        Item {
            width: scroll.availableWidth
            implicitHeight: column.implicitHeight + Theme.pad * 2

            ColumnLayout {
                id: column
                x: Math.max(Theme.pad, (parent.width - width) / 2)
                y: Theme.pad
                width: Math.min(parent.width - Theme.pad * 2, Theme.bodySize * 110)
                spacing: Theme.pad * 0.75

                RowLayout {
                    spacing: Theme.gap
                    Layout.fillWidth: true

                    ColumnLayout {
                        spacing: 2
                        Layout.fillWidth: true

                        UqLabel {
                            text: tab.title
                            font.pointSize: Theme.titleSize
                            font.weight: Font.DemiBold
                            Accessible.role: Accessible.Heading
                            Layout.fillWidth: true
                        }
                        UqLabel {
                            text: tab.summary
                            visible: text !== ""
                            color: Theme.textMuted
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                    }
                    RowLayout {
                        id: headerRow
                        spacing: Theme.gap
                    }
                }
                GridLayout {
                    id: grid
                    columns: 1
                    rowSpacing: Theme.pad * 0.75
                    Layout.fillWidth: true
                }
            }
        }
    }
}
