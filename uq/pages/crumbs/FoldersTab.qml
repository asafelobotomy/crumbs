// Folders: where the space in the home folder or on a drive is, folder by folder, and which grew.
// One `map` answer holds every big folder, so going in and out reads nothing again.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "space.js" as Space
import "storage.js" as Storage

SettingsTab {
    id: tab

    /// The page (Page.qml).
    property var host
    /// The rows of Space.drivesView().
    property var drives: []
    property bool loading: false
    property bool loaded: false
    property bool again: false
    property var view: ({ root: "", folders: {}, since: "", grew: [], problem: "", note: "" })
    /// The folder shown.
    property string here: ""
    readonly property var places: Storage.places(tab.drives)
    readonly property var rows: Storage.folderRows(tab.view, tab.here)

    function refresh() {
        if (!tab.host || !tab.host.ctx)
            return;
        if (tab.loading) {
            tab.again = true;
            return;
        }
        tab.loading = true;
        const at = tab.places[Math.max(0, place.currentIndex)] || tab.places[0];
        tab.host.ctx.command.run("map", [at.path], result => {
            tab.loading = false;
            if (!Logic.isCancelled(result)) {
                tab.loaded = true;
                tab.view = Storage.mapView(result);
                if (tab.view.folders[tab.here] === undefined)
                    tab.here = tab.view.root;
            }
            if (tab.again) {
                tab.again = false;
                tab.refresh();
            }
        });
    }

    function autoload() {
        if (tab.visible && !tab.loaded && !tab.loading)
            tab.refresh();
    }

    title: "Folders"
    iconName: "folder"
    onVisibleChanged: tab.autoload()

    Connections {
        target: tab.host
        function onCtxChanged() {
            tab.autoload();
        }
    }

    SettingsCard {
        title: "Where the space is"
        iconName: "folder"
        help: "Open a folder to see what in it takes the space. Nothing here removes anything."
        wide: true
        Layout.fillWidth: true

        SettingRow {
            settingId: "folders"
            iconName: "drive-harddisk"
            label: "Look in"
            highlight: tab.host ? tab.host.highlight : ""
            Layout.fillWidth: true

            UqComboBox {
                id: place
                model: tab.places.map(p => p.text)
                Accessible.name: "Look in"
                onActivated: tab.refresh()
            }
            QQC2.Button {
                text: "Refresh"
                enabled: !tab.loading
                onClicked: tab.refresh()
            }
        }
        QQC2.ProgressBar {
            indeterminate: true
            visible: tab.loading
            Layout.fillWidth: true
        }
        UqLabel {
            text: "Adding up your folders. This can take a minute on a big disk."
            visible: tab.loading && !tab.loaded
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        ErrorCard {
            title: "Couldn't add up the folders"
            detail: tab.view.problem
            visible: tab.view.problem !== ""
            Layout.fillWidth: true
        }
        RowLayout {
            spacing: 4
            visible: tab.view.root !== ""
            Layout.fillWidth: true

            Flow {
                spacing: 4
                Layout.fillWidth: true

                Repeater {
                    model: tab.view.root === "" ? [] : Storage.crumbsTo(tab.view, tab.here, tab.view.root.indexOf("/home/") === 0 ? "Home folder" : Space.driveName(tab.view.root))

                    QQC2.Button {
                        required property var modelData
                        text: modelData.name + (modelData.path === tab.here ? "" : "  ›")
                        flat: true
                        enabled: modelData.path !== tab.here
                        onClicked: tab.here = modelData.path
                    }
                }
            }
            UqLabel {
                text: tab.view.folders[tab.here] !== undefined ? Logic.size(tab.view.folders[tab.here].size) : ""
                font.bold: true
            }
            QQC2.Button {
                text: "Show in folder"
                onClicked: Qt.openUrlExternally(Space.folderUrl(tab.here))
            }
        }
        Repeater {
            model: tab.rows

            RowLayout {
                id: row
                required property var modelData
                spacing: 12
                Layout.fillWidth: true

                ColumnLayout {
                    spacing: 4
                    Layout.fillWidth: true

                    RowLayout {
                        spacing: 12
                        Layout.fillWidth: true

                        UqLabel {
                            text: row.modelData.name
                            opacity: row.modelData.path === "" ? 0.7 : 1
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }
                        UqLabel {
                            text: row.modelData.change === "" ? "" : row.modelData.change + " since " + tab.view.since
                            visible: text !== ""
                            opacity: 0.7
                            font.pixelSize: 12
                        }
                        UqLabel {
                            text: row.modelData.sizeText
                        }
                    }
                    Item {
                        implicitHeight: 6
                        Accessible.ignored: true
                        Layout.fillWidth: true

                        Rectangle {
                            anchors.fill: parent
                            radius: 3
                            opacity: 0.2
                            color: tab.host ? tab.host.accentColor() : "steelblue"
                        }
                        Rectangle {
                            width: Math.max(4, parent.width * row.modelData.part)
                            height: parent.height
                            radius: 3
                            color: tab.host ? tab.host.accentColor() : "steelblue"
                        }
                    }
                }
                QQC2.Button {
                    text: row.modelData.opens || row.modelData.path === "" ? "Open" : "Show in folder"
                    // Lines that are no folder keep the button's room, so the bars line up.
                    opacity: row.modelData.path === "" ? 0 : 1
                    enabled: row.modelData.path !== ""
                    Accessible.name: text + ", " + row.modelData.name
                    Layout.preferredWidth: 130
                    onClicked: {
                        if (row.modelData.opens)
                            tab.here = row.modelData.path;
                        else
                            Qt.openUrlExternally(Space.folderUrl(row.modelData.path));
                    }
                }
            }
        }
    }
    SettingsCard {
        title: tab.view.since === "" ? "What grew" : "What grew since " + tab.view.since
        iconName: "office-chart-line"
        help: "Compares with about a week ago. crumBS keeps the folder sizes on this computer only."
        visible: tab.view.root !== ""
        wide: true
        Layout.fillWidth: true

        UqLabel {
            text: tab.view.note
            visible: text !== ""
            opacity: 0.7
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
        Repeater {
            model: tab.view.grew

            RowLayout {
                id: grown
                required property var modelData
                spacing: 12
                Layout.fillWidth: true

                UqLabel {
                    text: grown.modelData.name
                    elide: Text.ElideMiddle
                    Layout.fillWidth: true
                }
                UqLabel {
                    text: grown.modelData.change
                    font.bold: true
                }
                UqLabel {
                    text: "now " + grown.modelData.sizeText
                    opacity: 0.7
                }
                QQC2.Button {
                    text: "Show in folder"
                    onClicked: Qt.openUrlExternally(Space.folderUrl(grown.modelData.path))
                }
            }
        }
    }
}
