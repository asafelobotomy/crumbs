// Storage and cleanup: what crumBS finds, and what the person chooses to remove. Everything goes
// through the crumbs command line (page.toml); logic.js reads its answers and words the result.
// The page never forces a removal: crumBS's own refusals are shown as they are.
// Laid out like Settings' own pages (uq_api = 2): tabs of cards.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.uq.settings
import "logic.js" as Logic
import "overview.js" as Overview

SettingsPage {
    id: page

    property var ctx
    property var theme
    /// The [[setting]] row Settings search jumped to; the rows flash, and their tab opens.
    property string highlight
    /// The preferences that aren't at their default, which Settings marks and can put back.
    readonly property var changedSettings: prefs.changed
    function resetSetting(settingId) {
        prefs.putBack(settingId);
    }
    /// The key of the row whose write is running, "" when none. Only one write runs at a time.
    property string workingKey: ""
    /// The command id of the write that is running, "" when none.
    property string workingCommand: ""
    readonly property bool busy: page.workingKey !== ""
    /// What each write said, by row key: {message, manual, detail, failed}.
    property var notes: ({})
    property var openedWith: null
    /// The keys of the kinds whose "Show what's in it" is open.
    property var openRows: ({})

    pageId: "crumbs"

    function toggleRow(key) {
        page.openRows = Logic.withNote(page.openRows, key, page.openRows[key] !== true);
    }

    function noteFor(key) {
        return page.notes[key] || null;
    }

    function errorColor() {
        const colors = page.ctx && page.ctx.theme ? page.ctx.theme.colors : null;
        return (colors && colors.error) || "red";
    }

    function accentColor() {
        const colors = page.ctx && page.ctx.theme ? page.ctx.theme.colors : null;
        return (colors && colors.accent) || "steelblue";
    }

    /// Runs one write (a confirmed command) for the row `key`, then `done(result)` unless the
    /// person cancelled. A cancel changes nothing and shows nothing.
    function write(key, command, args, done, sectionKey) {
        if (page.busy || !page.ctx)
            return;
        const why = Logic.argsProblem(command, args);
        if (why !== "") {
            page.notes = Logic.withNote(page.notes, key, { message: why, manual: [], detail: [], failed: true });
            return;
        }
        page.notes = Logic.withNote(page.notes, key, null);
        if (sectionKey)
            page.notes = Logic.withNote(page.notes, sectionKey, null);
        page.workingKey = key;
        page.workingCommand = command;
        page.ctx.command.run(command, args, result => {
            page.workingKey = "";
            page.workingCommand = "";
            if (Logic.isCancelled(result))
                return;
            const note = Logic.outcome(result);
            page.notes = Logic.withNote(page.notes, key, note);
            // A re-read can drop the row (an app that is gone), so the section shows it too.
            if (sectionKey)
                page.notes = Logic.withNote(page.notes, sectionKey, note);
            if (done)
                done(result);
            driveList.refresh();
        });
    }

    /// Runs one write for the uninstall dialog, which shows the answer itself: `done(result)`
    /// always follows, a cancel included. Like write(), it holds every other change button.
    function runOne(key, command, args, done) {
        if (page.busy || !page.ctx)
            return false;
        const why = Logic.argsProblem(command, args);
        if (why !== "") {
            done({ error: why });
            return true;
        }
        page.workingKey = key;
        page.workingCommand = command;
        page.ctx.command.run(command, args, result => {
            page.workingKey = "";
            page.workingCommand = "";
            done(result);
        });
        return true;
    }

    /// Runs settings changes one after another (`steps` from Prefs.categorySteps, or one
    /// [command, args] pair), stopping at the first that crumBS refuses; then `done()`.
    function change(key, steps, done) {
        if (page.busy || !page.ctx || steps.length === 0)
            return;
        const [command, args] = steps[0];
        const why = Logic.argsProblem(command, args);
        if (why !== "") {
            page.notes = Logic.withNote(page.notes, key, { message: why, manual: [], detail: [], failed: true });
            return;
        }
        page.notes = Logic.withNote(page.notes, key, null);
        page.workingKey = key;
        page.workingCommand = command;
        page.ctx.command.run(command, args, result => {
            page.workingKey = "";
            page.workingCommand = "";
            const env = Logic.envelope(result);
            if (!env.ok) {
                page.notes = Logic.withNote(page.notes, key, Logic.outcome(result));
                if (done)
                    done();
                return;
            }
            space.stale = true;
            if (steps.length > 1)
                page.change(key, steps.slice(1), done);
            else if (done)
                done();
        });
    }

    /// "3.6 GB" for a kind of file the overview has sized, "" for one it hasn't.
    function foundText(category) {
        return Overview.foundText(category, [space.view, space.offView, system.view]);
    }

    /// Puts every setting back to its default, after uQ has asked.
    function resetSettings() {
        page.write("pref:all", "config-reset-all", [], () => space.stale = true);
    }

    /// uQ keeps Settings pages open in the background and calls this when the page is shown
    /// again: what may have changed meanwhile is read again. The space you can free always, the
    /// apps only if their tab has listed them (and no uninstall dialog is open). The history
    /// follows its file already, and the system reads stay "only when asked".
    function refresh() {
        if (!page.ctx || page.ctx !== page.openedWith)
            return;
        space.reread();
        driveList.refresh();
        if (appList.loaded && !appList.dialog.visible)
            appList.reread();
    }

    // Read the cheap things now: the space you can free, and (followed from then on) the history.
    // The rest is read when its tab is opened or when asked.
    onCtxChanged: {
        if (page.ctx && page.ctx !== page.openedWith) {
            page.openedWith = page.ctx;
            driveList.refresh();
            space.refresh();
            recent.start();
            tips.refresh();
        }
    }

    SettingsTab {
        title: "Overview"
        iconName: "drive-harddisk"

        SettingsCard {
            title: "Your drives"
            iconName: "drive-harddisk"
            visible: driveList.view.rows.length > 0 || driveList.view.problem !== ""
            wide: true
            Layout.fillWidth: true

            DrivesSection {
                id: driveList
                host: page
                Layout.fillWidth: true
            }
        }
        SettingsCard {
            title: "Space you can free"
            iconName: "edit-clear-all"
            help: "Caches and old files crumBS found in your home folder."
            wide: true
            Layout.fillWidth: true

            SpaceSection {
                id: space
                host: page
                Layout.fillWidth: true
            }
        }
        SettingsCard {
            title: "System space"
            iconName: "computer"
            help: "Looking is free. Cleaning system files asks for your password."
            wide: true
            Layout.fillWidth: true

            SystemSection {
                id: system
                host: page
                Layout.fillWidth: true
            }
        }
        SettingsCard {
            title: "Worth a look"
            iconName: "dialog-information"
            help: "Space crumBS sees but leaves to you or another app."
            visible: tips.view.rows.length > 0 || tips.view.problem !== ""
            wide: true
            Layout.fillWidth: true

            AdviceSection {
                id: tips
                host: page
                Layout.fillWidth: true
            }
        }
    }

    FoldersTab {
        host: page
        drives: driveList.view.rows
    }

    BigTab {
        id: big
        host: page
    }

    DupesTab {
        host: page
    }

    SettingsTab {
        title: "Apps"
        iconName: "applications-all"

        SettingsCard {
            title: "Your apps"
            iconName: "applications-all"
            help: "Uninstall shows everything it would remove before it removes anything."
            wide: true
            Layout.fillWidth: true

            AppsSection {
                id: appList
                host: page
                Layout.fillWidth: true
            }
        }
    }

    SettingsTab {
        title: "Leftovers"
        iconName: "edit-delete"

        SettingsCard {
            title: "Leftovers of removed apps"
            iconName: "folder"
            help: "Files in your home folder that belong to no installed app. They go to the trash."
            wide: true
            Layout.fillWidth: true

            LeftoversSection {
                host: page
                Layout.fillWidth: true
            }
        }
        SettingsCard {
            title: "System leftovers"
            iconName: "folder-root"
            help: "Folders in /opt that no package owns. Deleting them needs your password."
            wide: true
            Layout.fillWidth: true

            SystemLeftovers {
                host: page
                Layout.fillWidth: true
            }
        }
    }

    SettingsTab {
        title: "History"
        iconName: "document-open-recent"

        SettingsCard {
            title: "Recent cleanups"
            iconName: "edit-undo"
            help: "What went to the trash can be put back."
            wide: true
            Layout.fillWidth: true

            HistorySection {
                id: recent
                host: page
                Layout.fillWidth: true
            }
        }
    }

    PreferencesTab {
        id: prefs
        host: page
    }
}
