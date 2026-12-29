// The last step of the guided cleanup: everything marked, by what happens to it; then, once
// confirmed, each run as it goes and what it freed.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.uq.settings
import "qrc:/crumbs/page/logic.js" as Logic
import "wizard.js" as Wizard

UqScrollView {
    id: review

    /// The plan (Wizard.plan), and "" | "running" | "done".
    property var steps: []
    property string phase: ""
    /// What each step of the plan said, by its index: {message, failed, freed, detail}.
    property var results: ({})
    property int at: -1
    readonly property var groups: Wizard.groups(review.steps)
    readonly property real freed: Object.keys(review.results).reduce((n, k) => n + review.results[k].freed, 0)
    readonly property int failures: Object.keys(review.results).filter(k => review.results[k].failed).length

    contentWidth: availableWidth
    clip: true

    Item {
        width: review.availableWidth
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

                UqLabel {
                    objectName: "wizardHeadline"
                    text: review.phase === "done" ? (review.failures > 0 ? "Finished, with " + Logic.plural(review.failures, "problem", "problems") : "All done")
                        : review.phase === "running" ? "Cleaning up…"
                        : review.steps.length === 0 ? "Nothing is marked" : "Ready to clean up"
                    font.weight: Font.DemiBold
                    font.pointSize: Theme.bodySize + 2
                    Accessible.role: Accessible.Heading
                }
                UqLabel {
                    text: review.phase === "done" ? "Freed " + Logic.size(review.freed) + ". What went to the trash is on the History tab, and can be put back from there."
                        : review.phase === "running" ? "Step " + (review.at + 1) + " of " + review.steps.length + ". Leave the window open."
                        : review.steps.length === 0 ? "Go back and mark what you want to clean."
                        : "Nothing has been removed yet. Check the list, then press Clean up now. You are asked once more."
                    color: Theme.textMuted
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                ProgressBar {
                    visible: review.phase === "running"
                    from: 0
                    to: Math.max(1, review.steps.length)
                    value: Math.max(0, review.at)
                    Layout.fillWidth: true
                }
                Rectangle {
                    color: Theme.line
                    implicitHeight: 1
                    visible: review.steps.length > 0
                    Layout.fillWidth: true
                }

                // Before: what is marked, by what happens to it.
                Repeater {
                    model: review.phase === "" ? review.groups : []

                    RowLayout {
                        id: group
                        required property var modelData
                        spacing: Theme.pad * 0.6
                        Layout.fillWidth: true

                        Rectangle {
                            implicitWidth: 4
                            radius: 2
                            color: group.modelData.forGood ? Theme.error : Theme.accent
                            Layout.fillHeight: true
                        }
                        ColumnLayout {
                            spacing: 1
                            Layout.fillWidth: true

                            UqLabel {
                                text: group.modelData.title + " (" + group.modelData.names.length + ")"
                                font.weight: Font.DemiBold
                            }
                            UqLabel {
                                text: group.modelData.names.slice(0, 12).join(", ") + (group.modelData.names.length > 12 ? " and " + (group.modelData.names.length - 12) + " more" : "")
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                            UqLabel {
                                text: group.modelData.how
                                color: group.modelData.forGood ? Theme.error : Theme.textMuted
                                font.pointSize: Theme.smallSize
                            }
                        }
                        UqLabel {
                            text: Logic.size(group.modelData.bytes)
                            font.weight: Font.DemiBold
                            Layout.alignment: Qt.AlignTop
                        }
                    }
                }

                // During and after: each run, and what it said.
                Repeater {
                    model: review.phase === "" ? [] : review.steps

                    RowLayout {
                        id: run
                        required property var modelData
                        required property int index
                        readonly property var said: review.results[run.index] || null
                        spacing: Theme.pad * 0.6
                        Layout.fillWidth: true

                        UqLabel {
                            text: run.said ? (run.said.failed ? "✕" : "✓") : (review.at === run.index ? "…" : "·")
                            color: run.said ? (run.said.failed ? Theme.error : Theme.success) : Theme.textMuted
                            font.weight: Font.DemiBold
                            horizontalAlignment: Text.AlignHCenter
                            Layout.preferredWidth: Theme.bodySize * 1.6
                            Layout.alignment: Qt.AlignTop
                        }
                        ColumnLayout {
                            spacing: 1
                            Layout.fillWidth: true

                            UqLabel {
                                text: run.modelData.title + ": " + run.modelData.names.join(", ")
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                            UqLabel {
                                text: run.said ? [run.said.message].concat(run.said.detail).join("\n") : (review.at === run.index ? "Working…" : "Waiting")
                                color: run.said && run.said.failed ? Theme.error : Theme.textMuted
                                font.pointSize: Theme.smallSize
                                wrapMode: Text.Wrap
                                Layout.fillWidth: true
                            }
                        }
                    }
                }
            }
        }
    }
}
