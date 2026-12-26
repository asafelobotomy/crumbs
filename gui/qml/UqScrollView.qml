// uq-qml 1.2.0
// A ScrollView with uQ's scroll bars (UqScrollBar), and room kept beside the content for the one
// down the side, so a bar that always shows never covers a control. Needs UqScrollBar.qml beside
// it. `reserve: false` lets the content run under the bar (a view with margins of its own).
import QtQuick
import QtQuick.Controls

ScrollView {
    id: view

    /// Keep room for the vertical bar while it shows.
    property bool reserve: true
    /// The room kept now.
    readonly property int barRoom: reserve ? vbar.room : 0

    rightPadding: leftToRight ? barRoom : 0
    leftPadding: leftToRight ? 0 : barRoom
    readonly property bool leftToRight: !mirrored

    ScrollBar.vertical: UqScrollBar {
        id: vbar
        parent: view
        x: view.mirrored ? 0 : view.width - width
        y: view.topPadding
        height: view.availableHeight
    }
    ScrollBar.horizontal: UqScrollBar {
        id: hbar
        parent: view
        x: view.leftPadding
        y: view.height - height
        width: view.availableWidth
    }
}
