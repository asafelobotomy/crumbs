// One drive on the dashboard: a ring for how full it is, its name and what is free. A drive that
// is almost full is drawn in the warning colour and says so.
import QtQuick
import QtQuick.Layouts
import org.uq.settings

Rectangle {
    id: tile

    /// One row of Space.drivesView: {mount, name, part, text, freeText, low}.
    property var drive
    readonly property color tint: tile.drive.low ? Theme.error : Theme.accent

    implicitHeight: row.implicitHeight + Theme.pad * 1.4
    implicitWidth: Theme.bodySize * 30
    radius: Theme.radius
    color: Theme.surface
    border.width: 1
    border.color: tile.drive.low ? Qt.alpha(Theme.error, 0.6) : Theme.line
    Accessible.role: Accessible.ProgressBar
    Accessible.name: tile.drive.name + ", " + tile.drive.text + ", " + tile.drive.freeText + (tile.drive.low ? ", almost full" : "")

    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: Theme.pad * 0.7
        spacing: Theme.pad * 0.8

        Canvas {
            id: ring
            readonly property real part: tile.drive.part
            readonly property color tint: tile.tint
            readonly property color track: Qt.alpha(Theme.text, 0.12)
            implicitWidth: Math.round(Theme.bodySize * 6.4)
            implicitHeight: implicitWidth
            onPartChanged: requestPaint()
            onTintChanged: requestPaint()
            onTrackChanged: requestPaint()
            onPaint: {
                const g = getContext("2d");
                g.reset();
                const c = width / 2;
                const r = c - 5;
                g.lineWidth = 8;
                g.lineCap = "round";
                g.strokeStyle = ring.track;
                g.beginPath();
                g.arc(c, c, r, 0, Math.PI * 2);
                g.stroke();
                g.strokeStyle = ring.tint;
                g.beginPath();
                g.arc(c, c, r, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * Math.max(0.01, ring.part));
                g.stroke();
            }

            UqLabel {
                anchors.centerIn: parent
                text: Math.round(tile.drive.part * 100) + "%"
                font.bold: true
                Accessible.ignored: true
            }
        }
        ColumnLayout {
            spacing: 2
            Layout.fillWidth: true

            UqLabel {
                text: tile.drive.name
                font.bold: true
                font.pointSize: Theme.bodySize + 1
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            UqLabel {
                text: (tile.drive.low ? "Almost full: " : "") + tile.drive.freeText
                color: tile.drive.low ? Theme.error : Theme.text
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            UqLabel {
                text: tile.drive.text
                color: Theme.textMuted
                font.pointSize: Theme.smallSize
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            UqLabel {
                text: tile.drive.mount
                visible: tile.drive.mount !== "/"
                color: Theme.textMuted
                font.pointSize: Theme.smallSize
                elide: Text.ElideMiddle
                Layout.fillWidth: true
            }
        }
    }
}
