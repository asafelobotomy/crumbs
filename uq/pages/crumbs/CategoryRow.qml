// One category of reclaimable space as a framed tile: its plain name and how it is cleaned on the
// left, how much and the button that cleans it up on the right, in the same frame.
// Which command runs comes from logic.js (cleanCommandFor), so a category is never cleaned under
// a gentler question than its kind needs.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "overview.js" as Overview
import "prefs.js" as Prefs

QQC2.Frame {
    id: row

    property var host
    /// One entry of Logic.categories().
    property var item
    property string cleanText: "Clean up"
    readonly property string key: "category:" + (row.item ? row.item.category : "")

    /// A kind that is switched off: shown faded, with a button that includes it again.
    property bool off: false
    /// Kept by the page: a re-read replaces the rows, and an open one stays open.
    readonly property bool opened: !!row.host && row.host.openRows[row.key] === true

    /// Called when a cleanup finished (not cancelled): the section reads its space again. It is
    /// the section's own function, so it still works if a re-read has replaced this row.
    property var after

    function clean() {
        if (!row.host || !row.item || row.item.command === null)
            return;
        row.host.write(row.key, row.item.command, [row.item.category], row.after);
    }

    padding: 12

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        RowLayout {
            spacing: 16
            Layout.fillWidth: true

            ColumnLayout {
                spacing: 2
                Layout.fillWidth: true

                UqLabel {
                    text: row.item.label
                    font.bold: true
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: [row.item.heldText, Overview.sharedText(row.item.shared)].filter(t => t !== "").join(" ")
                    visible: text !== "" && !row.off
                    wrapMode: Text.Wrap
                    opacity: 0.7
                    Layout.fillWidth: true
                }
                UqLabel {
                    id: detail
                    text: row.item.error !== null ? row.item.error : (row.off ? "Switched off, so Clean up leaves it alone" : row.item.how)
                    visible: text !== ""
                    wrapMode: Text.Wrap
                    opacity: row.item.error !== null ? 1 : 0.7
                    Layout.fillWidth: true
                }
            }
            ColumnLayout {
                spacing: 4
                Layout.alignment: Qt.AlignVCenter

                UqLabel {
                    text: row.item.error !== null ? "Couldn't check this" : [row.item.sizeText, row.item.itemsText].filter(t => t !== "").join(" · ")
                    Layout.alignment: Qt.AlignRight
                }
                RowLayout {
                    spacing: 8
                    Layout.alignment: Qt.AlignRight

                    QQC2.Button {
                        text: row.opened ? "Hide what's in it" : "Show what's in it"
                        flat: true
                        visible: row.item.items > 0
                        onClicked: row.host.toggleRow(row.key)
                    }
                    QQC2.Button {
                        text: row.cleanText
                        visible: !row.off && row.item.command !== null && row.item.error === null
                        enabled: !!row.host && !row.host.busy && row.item.items > row.item.held
                        onClicked: row.clean()
                    }
                    QQC2.Button {
                        text: "Include"
                        visible: row.off
                        enabled: !!row.host && !row.host.busy
                        onClicked: row.host.change(row.key, [Prefs.includeStep(row.item.category)], row.after)
                    }
                }
            }
        }
        // The row's size next to the biggest row's, as a bar.
        Item {
            visible: !row.off && row.item.share !== undefined && row.item.items > 0 && row.item.error === null
            implicitHeight: 4
            Layout.fillWidth: true

            Rectangle {
                anchors.fill: parent
                radius: 2
                opacity: 0.2
                color: row.host ? row.host.accentColor() : "steelblue"
            }
            Rectangle {
                width: parent.width * Math.max(0.02, row.item.share || 0)
                height: parent.height
                radius: 2
                color: row.host ? row.host.accentColor() : "steelblue"
            }
        }
        Binding {
            target: detail
            property: "color"
            value: row.host ? row.host.errorColor() : "red"
            when: row.item.error !== null
        }
        ItemList {
            visible: row.opened
            host: row.host
            item: row.opened ? row.item : null
            after: row.after
            Layout.fillWidth: true
        }
        Outcome {
            host: row.host
            noteKey: row.key
            Layout.fillWidth: true
        }
    }
}
