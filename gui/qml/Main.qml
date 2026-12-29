// crumBS's window: a sidebar of tabs, the dashboard first, then one tab for each way of freeing
// space. The tabs are the sections of the Storage and cleanup page of uQ Settings
// (uq/pages/crumbs), so the window and the page do the same things in the same words.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Crumbs.Host
import org.uq.settings
import "qrc:/crumbs/page" as Page

ApplicationWindow {
    id: win

    /// The tabs in the sidebar's order: the key `--tab` takes, the name shown, the icon.
    readonly property var tabs: [
        { key: "dashboard", title: "Dashboard", icon: "dashboard" },
        { key: "wizard", title: "Guided cleanup", icon: "wizard" },
        { key: "clean", title: "Clean up", icon: "clean" },
        { key: "system", title: "System", icon: "system" },
        { key: "big", title: "Big files", icon: "big" },
        { key: "folders", title: "Folders", icon: "folders" },
        { key: "duplicates", title: "Duplicates", icon: "duplicates" },
        { key: "apps", title: "Apps", icon: "apps" },
        { key: "leftovers", title: "Leftovers", icon: "leftovers" },
        { key: "history", title: "History", icon: "history" },
        { key: "preferences", title: "Preferences", icon: "settings" }
    ]
    property int current: 0
    readonly property bool ready: Host.programFound && cmds.problem === ""

    function openTab(key) {
        const i = win.tabs.findIndex(t => t.key === key);
        if (i >= 0)
            win.current = i;
    }

    /// A short reading beside a tab's name, "" for none.
    function badge(key) {
        if (key === "clean")
            return space.view.total > 0 ? space.view.totalText : "";
        if (key === "system")
            return system.checked && system.view.total > 0 ? system.view.totalText : "";
        if (key === "leftovers")
            return leftovers.loaded && leftovers.rows.length > 0 ? String(leftovers.rows.length) : "";
        return "";
    }

    width: 1180
    height: 780
    minimumWidth: 820
    minimumHeight: 540
    visible: true
    title: "crumBS"
    color: Theme.bg
    // For the few controls the window's own style leaves to Qt's.
    palette.window: Theme.bg
    palette.windowText: Theme.text
    palette.base: Theme.surface
    palette.text: Theme.text
    palette.button: Theme.surfaceAlt
    palette.buttonText: Theme.text
    palette.highlight: Theme.accent
    palette.highlightedText: Theme.accentText
    palette.placeholderText: Theme.textMuted

    Component.onCompleted: {
        cmds.ensure();
        if (Host.startTab !== "")
            win.openTab(Host.startTab);
        if (!win.ready)
            return;
        // The cheap reads now; every other tab reads when it is first opened, or when asked.
        host.ctx = cmds.ctx;
        host.refreshDrives();
        space.refresh();
        recent.start();
        dashboard.refresh();
    }

    Connections {
        target: Host
        function onRaiseRequested(tab) {
            if (tab !== "")
                win.openTab(tab);
            win.show();
            win.raise();
            win.requestActivate();
        }
    }

    Commands {
        id: cmds
        asker: confirm
    }
    WindowHost {
        id: host
        sizedViews: [space.view, space.offView, system.view]
        onSettingsChanged: space.stale = true
    }
    ConfirmDialog {
        id: confirm
    }

    Shortcut {
        sequences: [StandardKey.Quit]
        onActivated: Qt.quit()
    }
    Shortcut {
        sequence: "F5"
        enabled: win.ready
        onActivated: dashboard.refresh()
    }
    Shortcut {
        sequence: "Ctrl+Tab"
        onActivated: win.current = (win.current + 1) % win.tabs.length
    }
    Shortcut {
        sequence: "Ctrl+Shift+Tab"
        onActivated: win.current = (win.current + win.tabs.length - 1) % win.tabs.length
    }

    RowLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            color: Theme.surface
            Layout.preferredWidth: Math.round(Theme.bodySize * 21)
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: Theme.padSmall
                spacing: 2

                RowLayout {
                    spacing: Theme.gap + 2
                    Layout.margins: Theme.padSmall
                    Layout.bottomMargin: Theme.pad * 0.6

                    Image {
                        source: Qt.resolvedUrl("../icons/crumbs.svg")
                        sourceSize: Qt.size(34, 34)
                        Accessible.ignored: true
                    }
                    ColumnLayout {
                        spacing: 0

                        UqLabel {
                            text: "crumBS"
                            font.bold: true
                            font.pointSize: Theme.bodySize + 3
                        }
                        UqLabel {
                            text: "Storage and cleanup"
                            color: Theme.textMuted
                            font.pointSize: Theme.smallSize
                        }
                    }
                }
                Repeater {
                    model: win.tabs

                    NavButton {
                        required property var modelData
                        required property int index
                        objectName: "nav-" + modelData.key
                        text: modelData.title
                        iconName: modelData.icon
                        current: win.current === index
                        badge: win.badge(modelData.key)
                        onClicked: win.current = index
                        Layout.fillWidth: true
                        // History and Preferences sit apart from the ways of freeing space.
                        Layout.topMargin: modelData.key === "history" ? Theme.pad * 0.6 : 0
                    }
                }
                Item {
                    Layout.fillHeight: true
                }
                ProgressBar {
                    indeterminate: true
                    visible: cmds.active > 0
                    Layout.fillWidth: true
                    Layout.leftMargin: Theme.padSmall
                    Layout.rightMargin: Theme.padSmall
                }
                UqLabel {
                    objectName: "workingLine"
                    text: host.busy ? "Working…" : (cmds.active > 0 ? "Looking…" : "crumBS " + Host.version)
                    color: Theme.textMuted
                    font.pointSize: Theme.smallSize
                    Layout.margins: Theme.padSmall
                }
            }
            Rectangle {
                anchors.right: parent.right
                width: 1
                height: parent.height
                color: Theme.line
            }
        }

        // Without the crumbs program (or its command table) there is nothing to show.
        ColumnLayout {
            visible: !win.ready
            spacing: Theme.gap
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: Theme.pad * 2

            Item {
                Layout.fillHeight: true
            }
            UqLabel {
                text: "crumBS can't start"
                font.pointSize: Theme.titleSize
                font.weight: Font.DemiBold
            }
            UqErrorLine {
                objectName: "startProblem"
                text: !Host.programFound ? "The crumbs program isn't installed at " + Host.program + ". Install the crum-bs package, then open this window again." : cmds.problem
                Layout.fillWidth: true
            }
            Item {
                Layout.fillHeight: true
            }
        }

        StackLayout {
            id: stack
            visible: win.ready
            currentIndex: win.current
            Layout.fillWidth: true
            Layout.fillHeight: true

            Dashboard {
                id: dashboard
                host: host
                space: space
                system: system
                big: big
                dupes: dupes
                apps: appList
                leftovers: leftovers
                recent: recent
                onOpen: key => win.openTab(key)
            }
            Wizard {
                id: wizard
                commands: win.ready ? cmds : null
                onOpenTab: key => win.openTab(key)
                onCleaned: {
                    host.refreshDrives();
                    host.wrote();
                    space.refresh();
                    dashboard.refresh();
                }
            }
            SettingsTab {
                title: "Clean up"
                summary: "Caches and old files in your home folder. Each kind is cleaned on its own, and asks first."

                SettingsCard {
                    title: "Space you can free"
                    iconName: "edit-clear-all"
                    help: "Caches are deleted for good and build themselves again. Everything else goes to the trash, and crumBS can put it back."
                    wide: true

                    Page.SpaceSection {
                        id: space
                        host: host
                        Layout.fillWidth: true
                    }
                }
            }
            SettingsTab {
                title: "System"
                summary: "Space the whole system holds: old packages, the journal, crash dumps, snapshots."

                SettingsCard {
                    title: "System space"
                    iconName: "computer"
                    help: "Looking is free. Cleaning system files asks for your password."
                    wide: true

                    Page.SystemSection {
                        id: system
                        host: host
                        Layout.fillWidth: true
                    }
                }
            }
            Page.BigTab {
                id: big
                host: host
                summary: "Your biggest files, in your home folder and on your other drives."
            }
            Page.FoldersTab {
                host: host
                drives: host.drives.rows
                summary: "Which folders take the space, and which grew."
            }
            Page.DupesTab {
                id: dupes
                host: host
                summary: "Files you have more than once."
            }
            SettingsTab {
                title: "Apps"
                summary: "Uninstall shows everything it would remove before it removes anything."

                SettingsCard {
                    title: "Your apps"
                    iconName: "applications-all"
                    wide: true

                    Page.AppsSection {
                        id: appList
                        host: host
                        Layout.fillWidth: true
                    }
                }
            }
            SettingsTab {
                title: "Leftovers"
                summary: "Files that belong to no installed app."

                SettingsCard {
                    title: "Leftovers of removed apps"
                    iconName: "folder"
                    help: "Files in your home folder that belong to no installed app. They go to the trash."
                    wide: true

                    Page.LeftoversSection {
                        id: leftovers
                        host: host
                        Layout.fillWidth: true
                    }
                }
                SettingsCard {
                    title: "System leftovers"
                    iconName: "folder-root"
                    help: "Folders in /opt that no package owns. Deleting them needs your password."
                    wide: true

                    Page.SystemLeftovers {
                        host: host
                        Layout.fillWidth: true
                    }
                }
            }
            SettingsTab {
                title: "History"
                summary: "What crumBS removed. What went to the trash can be put back."

                SettingsCard {
                    title: "Recent cleanups"
                    iconName: "edit-undo"
                    wide: true

                    Page.HistorySection {
                        id: recent
                        host: host
                        Layout.fillWidth: true
                    }
                }
            }
            Page.PreferencesTab {
                host: host
                summary: "What crumBS looks at, what it leaves alone, and what it does by itself."
            }
        }
    }
}
