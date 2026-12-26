// The question a command asks before it changes anything (its `confirm` in page.toml), with
// Cancel and Confirm. Escape, or a click beside it, cancels; the keyboard starts on Cancel.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dialog

    property var answer: null
    property string question: ""
    /// A change that can't be put back: Confirm is drawn in the warning colour.
    readonly property bool forGood: /for good|can't be undone|can't be put back/.test(dialog.question)

    function ask(text, callback) {
        if (dialog.answer !== null) {
            // One question at a time: the second one is cancelled, never queued behind the first.
            Qt.callLater(() => callback(false));
            return;
        }
        dialog.question = text;
        dialog.answer = callback;
        dialog.open();
    }

    function settle(yes) {
        const callback = dialog.answer;
        dialog.answer = null;
        dialog.close();
        if (callback)
            callback(yes);
    }

    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    title: "Are you sure?"
    width: Math.min(parent ? parent.width - 48 : 480, 480)
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    onClosed: dialog.settle(false)
    onOpened: cancel.forceActiveFocus(Qt.TabFocusReason)

    contentItem: ColumnLayout {
        spacing: Theme.pad

        Label {
            objectName: "confirmQuestion"
            textFormat: Text.PlainText
            text: dialog.question
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        RowLayout {
            spacing: Theme.gap
            Layout.alignment: Qt.AlignRight

            PillButton {
                id: cancel
                objectName: "confirmCancel"
                text: "Cancel"
                onClicked: dialog.settle(false)
            }
            PillButton {
                objectName: "confirmYes"
                text: "Confirm"
                primary: true
                danger: dialog.forGood
                onClicked: dialog.settle(true)
            }
        }
    }
}
