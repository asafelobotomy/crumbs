// A thin bar; while it can't say how far it is, a piece of it slides, and only while it shows.
import QtQuick
import QtQuick.Templates as T
import Crumbs

T.ProgressBar {
    id: control

    implicitWidth: 160
    implicitHeight: 4

    background: Rectangle {
        radius: height / 2
        color: Qt.alpha(Theme.accent, 0.2)
    }
    contentItem: Item {
        clip: true

        Rectangle {
            visible: !control.indeterminate
            width: parent.width * control.visualPosition
            height: parent.height
            radius: height / 2
            color: Theme.accent
        }
        Rectangle {
            id: slider
            visible: control.indeterminate
            width: parent.width * 0.3
            height: parent.height
            radius: height / 2
            color: Theme.accent

            XAnimator on x {
                running: control.indeterminate && control.visible && !Theme.reduceMotion
                from: -slider.width
                to: slider.parent.width
                duration: 1300
                loops: Animation.Infinite
            }
        }
    }
}
