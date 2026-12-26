// uq-qml 1.2.0
// A scroll bar in uQ's look, the same in every app: a thin rounded handle that stays while there
// is more than fits, wide enough to grab. How wide it is and whether it hides while nothing
// scrolls follow uQ's Settings (Look and layouts > Scroll bars) through Theme. Use it wherever a
// list or page scrolls: `ScrollBar.vertical: UqScrollBar {}`. A ScrollView needs UqScrollView.
import QtQuick
import QtQuick.Templates as T

T.ScrollBar {
    id: bar

    /// Shown now: there is more than fits, and it isn't hiding.
    readonly property bool shown: size < 1 && size > 0 && policy !== T.ScrollBar.AlwaysOff
                                  && (!Theme.scrollAutoHide || active || recent.running)
    /// The room to keep free for it, so it never covers a row's end:
    /// `width: list.width - list.ScrollBar.vertical.room`. 0 while everything fits.
    readonly property int room: visible ? Math.ceil(orientation === Qt.Horizontal ? implicitHeight : implicitWidth) : 0

    implicitWidth: implicitContentWidth + leftPadding + rightPadding
    implicitHeight: implicitContentHeight + topPadding + bottomPadding
    padding: Theme.scrollInset
    hoverEnabled: true
    // Never too short to grab.
    minimumSize: Math.min(1, 28 / Math.max(28, orientation === Qt.Horizontal ? width : height))
    // Nothing to scroll: no bar, and no strip that takes clicks.
    visible: size < 1 && size > 0 && policy !== T.ScrollBar.AlwaysOff

    // The keyboard and code scroll without making the bar active: show it for them too.
    onPositionChanged: if (Theme.scrollAutoHide) recent.restart()
    Timer {
        id: recent
        interval: 900
    }

    contentItem: Rectangle {
        implicitWidth: Theme.scrollSize
        implicitHeight: Theme.scrollSize
        radius: Math.min(width, height) / 2
        color: bar.pressed ? Theme.accent : Theme.mix(Theme.surface, Theme.text, bar.hovered ? 0.65 : 0.45)
        opacity: bar.shown ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Theme.motionSlow } }
    }
}
