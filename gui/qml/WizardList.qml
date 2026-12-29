// One step of the guided cleanup: a list of things, each with a box to mark it.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.uq.settings
import "qrc:/crumbs/page/logic.js" as Logic

UqScrollView {
    id: step

    property string title: ""
    property string intro: ""
    /// The rows (wizard.js): {key, label, detail, bytes, sizeKnown, can}.
    property var rows: []
    /// {key: true} for every marked row, of all steps.
    property var marks: ({})
    property bool loading: false
    property string problem: ""
    /// What to say when there is nothing to list.
    property string emptyText: "Nothing here to clean."
    /// A button over the list ("Look for duplicates"), "" for none.
    property string actionText: ""

    signal marked(string key, bool on)
    signal markedAll(bool on)
    signal action()

    readonly property var usable: step.rows.filter(r => r.can)

    contentWidth: availableWidth
    clip: true

    Item {
        width: step.availableWidth
        implicitHeight: card.implicitHeight + Theme.pad

        Rectangle {
            id: card
            x: Math.max(0, (parent.width - width) / 2)
            width: Math.min(parent.width, Theme.bodySize * 110)
            implicitHeight: column.implicitHeight + Theme.pad * 1.6
            radius: Theme.radius
            color: Theme.surface
            border.width: 1
            border.color: Theme.line

            ColumnLayout {
                id: column
                anchors.fill: parent
                anchors.margins: Theme.pad
                anchors.topMargin: Theme.pad * 0.8
                anchors.bottomMargin: Theme.pad * 0.8
                spacing: Theme.gap

                RowLayout {
                    spacing: Theme.gap
                    Layout.fillWidth: true

                    ColumnLayout {
                        spacing: 2
                        Layout.fillWidth: true

                        UqLabel {
                            text: step.title
                            font.weight: Font.DemiBold
                            font.pointSize: Theme.bodySize + 2
                            Accessible.role: Accessible.Heading
                        }
                        UqLabel {
                            text: step.intro
                            color: Theme.textMuted
                            wrapMode: Text.Wrap
                            Layout.fillWidth: true
                        }
                    }
                    PillButton {
                        objectName: "wizardAction"
                        text: step.actionText
                        visible: step.actionText !== ""
                        enabled: !step.loading
                        onClicked: step.action()
                    }
                    PillButton {
                        text: "Mark all"
                        visible: step.usable.length > 1
                        onClicked: step.markedAll(true)
                    }
                    PillButton {
                        text: "Mark none"
                        visible: step.usable.length > 1
                        onClicked: step.markedAll(false)
                    }
                }
                Rectangle {
                    color: Theme.line
                    implicitHeight: 1
                    Layout.fillWidth: true
                }
                ProgressBar {
                    indeterminate: true
                    visible: step.loading
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: step.loading ? "Looking…" : (step.problem !== "" ? step.problem : step.emptyText)
                    visible: step.loading || step.problem !== "" || step.rows.length === 0
                    color: step.problem !== "" && !step.loading ? Theme.error : Theme.textMuted
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                Repeater {
                    model: step.loading ? [] : step.rows

                    RowLayout {
                        id: line
                        required property var modelData
                        spacing: Theme.pad * 0.6
                        Layout.fillWidth: true

                        CheckBox {
                            id: box
                            objectName: "mark-" + line.modelData.key
                            enabled: line.modelData.can
                            checked: step.marks[line.modelData.key] === true
                            Accessible.name: line.modelData.label
                            onToggled: step.marked(line.modelData.key, box.checked)
                            Layout.alignment: Qt.AlignTop
                            Layout.topMargin: 2
                        }
                        ColumnLayout {
                            spacing: 1
                            Layout.fillWidth: true

                            UqLabel {
                                text: line.modelData.label
                                elide: Text.ElideMiddle
                                opacity: line.modelData.can ? 1 : 0.6
                                Layout.fillWidth: true
                            }
                            UqLabel {
                                text: line.modelData.detail
                                visible: text !== ""
                                color: Theme.textMuted
                                font.pointSize: Theme.smallSize
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                        }
                        UqLabel {
                            text: line.modelData.sizeKnown ? (line.modelData.sizeText || Logic.size(line.modelData.bytes)) : "Size unknown"
                            color: step.marks[line.modelData.key] === true ? Theme.text : Theme.textMuted
                            font.weight: step.marks[line.modelData.key] === true ? Font.DemiBold : Font.Normal
                            Layout.alignment: Qt.AlignTop
                        }
                    }
                }
            }
        }
    }
}
