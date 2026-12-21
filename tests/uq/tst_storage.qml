// The Folders and Duplicates tabs and the automatic cleanup, against a fake ctx. Run with
// tst_page.qml, by the same command.
import QtQuick
import QtTest

StorageHarness {
    id: root

    /// The visible buttons that say `text`, in the page's order.
    function visibleButtons(text) {
        return root.all(root.loader.item, []).filter(i => i.text === text && i.clicked !== undefined && i.visible);
    }

    StorageCase {
        name: "StorageTools"
        harness: root

        function test_folders_open_level_by_level_with_one_read() {
            root.openTab("Folders");
            tryVerify(root.shows("Projects"));
            compare(root.runs("map"), [["run", "map", ["~"]]]);
            tryVerify(root.shows("What grew since 14 December"));
            tryVerify(root.shows("~/Projects/uq/target"));
            const tab = root.all(root.loader.item, []).find(i => i.here !== undefined && i.rows !== undefined);
            compare(tab.here, "/home/user");
            root.visibleButtons("Open").find(b => b.Accessible.name === "Open, Projects").clicked();
            compare(tab.here, "/home/user/Projects");
            tryVerify(() => root.visibleButtons("Open").some(b => b.Accessible.name === "Open, uq"));
            root.visibleButtons("Home folder  ›")[0].clicked();
            compare(tab.here, "/home/user");
            compare(root.runs("map").length, 1, "going in and out reads nothing again");
        }

        function test_folders_say_why_they_could_not_be_read() {
            root.fake.commands["map"] = {
                code: 2,
                output: { schema_version: 1, command: "map", data: null, errors: [{ source: "cli", message: "~ is not a folder" }] }
            };
            root.openTab("Folders");
            tryVerify(root.shows("Couldn't add up the folders"));
        }

        function test_duplicates_wait_to_be_asked() {
            root.openTab("Duplicates");
            compare(root.runs("dupes").length, 0, "it reads your files, so only when asked");
            root.findButton(root.loader.item, "Look for duplicates").clicked();
            tryVerify(root.shows("holiday.mkv"));
            compare(root.runs("dupes").length, 1);
            compare(root.visibleButtons("Store once…").length, 2, "not where the drives can't");
            compare(root.visibleButtons("Move to trash…").length, 5, "only the copies crumBS may move");
        }

        function test_duplicates_store_once_and_trash_a_copy() {
            root.openTab("Duplicates");
            root.findButton(root.loader.item, "Look for duplicates").clicked();
            tryVerify(() => root.visibleButtons("Store once…").length === 2);
            root.visibleButtons("Store once…")[0].clicked();
            tryVerify(root.idle);
            compare(root.runs("dupes-share"), [["run", "dupes-share", ["/home/user/Downloads/archlinux-2026.12.01-x86_64.iso"]]]);
            tryVerify(() => root.visibleButtons("Store once…").length === 1);
            root.visibleButtons("Move to trash…")[0].clicked();
            tryVerify(root.idle);
            compare(root.runs("dupes-trash"), [["run", "dupes-trash", ["/home/user/old laptop/holiday (1).mkv", "/home/user/Videos/holiday.mkv"]]]);
            tryVerify(root.shows("2 copies of 1.4 GB"));
            compare(root.runs("dupes").length, 1, "the list is kept, not looked for again");
        }

        function test_duplicates_store_all_once() {
            root.openTab("Duplicates");
            root.findButton(root.loader.item, "Look for duplicates").clicked();
            tryVerify(root.shows("Keep every file and free 8.7 GB"));
            root.findButton(root.loader.item, "Store all once…").clicked();
            tryVerify(root.idle);
            compare(root.runs("dupes-share-all").length, 1);
            tryVerify(() => root.runs("dupes").length === 2, 5000, "the list is read again");
        }

        function test_automatic_cleanup_is_switched_on_and_off() {
            root.openTab("Preferences");
            tryVerify(root.shows("Clean up once a day"));
            tryVerify(root.shows("Last freed 2.3 GB on 20 December."));
            const part = root.all(root.loader.item, []).find(i => i.settingId === "upkeep").parent;
            const toggle = root.all(part, []).find(i => i.toggled !== undefined);
            tryVerify(() => toggle.enabled);
            compare(toggle.checked, false, "off until switched on");
            root.fake.commands["upkeep-status"].output.data.enabled = true;
            toggle.checked = true;
            toggle.toggled();
            tryVerify(() => root.runs("upkeep-on").length === 1);
            tryVerify(() => toggle.checked === true);
            tryVerify(root.idle);
            root.fake.commands["upkeep-status"].output.data.enabled = false;
            toggle.checked = false;
            toggle.toggled();
            tryVerify(() => root.runs("upkeep-off").length === 1);
            tryVerify(() => toggle.checked === false);
        }
    }
}
