// One setting or one line of a card: a label on the left, its control(s) on the right; when the
// row is too narrow for both, the controls go under the label.
import QtQuick
import QtQuick.Layouts
import Crumbs

Item {
    id: row

    property string settingId
    readonly property bool isSettingRow: true
    property string label
    property string iconName: ""
    property string help: ""
    property bool wideControls: false
    property string highlight
    readonly property bool flashing: false
    default property alias content: slot.data
    readonly property bool stacked: {
        if (row.width <= 0 || slot.children.length === 0)
            return false;
        const icon = rowIcon.visible ? rowIcon.width + Theme.gap : 0;
        const label = row.label !== "" ? Math.min(labelMetrics.advanceWidth + 4, Theme.bodySize * 22) + Theme.gap * 2 : 0;
        const controls = row.wideControls ? Theme.bodySize * 22 : slot.implicitWidth;
        return icon + label + controls + Theme.gap > row.width;
    }

    implicitWidth: layout.implicitWidth
    implicitHeight: Math.max(layout.implicitHeight + 6, Math.round(Theme.bodySize * 3))
    Layout.fillWidth: true
    Accessible.role: Accessible.Grouping
    Accessible.name: row.label

    // A control with no name of its own is read out by the row's label.
    function nameControls(item, depth) {
        for (const c of item.children) {
            const control = c.placeholderText !== undefined || c.valueFromText !== undefined || c.currentIndex !== undefined && c.displayText !== undefined || c.checkable === true && c.text === "";
            if (control && c.Accessible.name === "")
                c.Accessible.name = Qt.binding(() => row.label);
            if (!control && depth > 0)
                row.nameControls(c, depth - 1);
        }
    }
    Component.onCompleted: row.nameControls(slot, 3)

    TextMetrics {
        id: labelMetrics
        font: labelText.font
        text: row.label
    }
    GridLayout {
        id: layout
        anchors.fill: parent
        columns: row.stacked ? 2 : 3
        columnSpacing: Theme.gap + 2
        rowSpacing: 4

        ThemeIcon {
            id: rowIcon
            name: row.iconName
            Layout.alignment: Qt.AlignVCenter
        }
        RowLayout {
            visible: row.label !== "" || !row.wideControls
            spacing: Theme.gap
            Layout.fillWidth: !row.wideControls || row.stacked
            Layout.columnSpan: rowIcon.visible ? 1 : 2

            UqLabel {
                id: labelText
                text: row.label
                wrapMode: Text.Wrap
                Layout.fillWidth: true
                Layout.maximumWidth: Math.ceil(labelMetrics.advanceWidth) + 4
            }
            HelpTip {
                tip: row.help
            }
            Item {
                Layout.fillWidth: true
            }
        }
        RowLayout {
            id: slot
            spacing: Theme.gap
            Layout.fillWidth: row.wideControls || row.stacked
            Layout.columnSpan: row.stacked ? 2 : 1
            Layout.alignment: Qt.AlignVCenter | (row.stacked ? Qt.AlignLeft : Qt.AlignRight)
        }
    }
}
