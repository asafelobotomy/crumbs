// The guided cleanup: one step for each place crumBS can free space. You mark what should go,
// step by step; the last step lists everything marked, and one question later it is all cleaned
// in one go. Nothing is removed before that answer.
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.uq.settings
import "qrc:/crumbs/page/logic.js" as Logic
import "qrc:/crumbs/page/overview.js" as Overview
import "qrc:/crumbs/page/space.js" as Space
import "qrc:/crumbs/page/storage.js" as Storage
import "qrc:/crumbs/page/apps.js" as Apps
import "wizard.js" as Wizard

Item {
    id: wizard

    /// The window's Commands.
    property var commands: null
    readonly property var steps: Wizard.STEPS
    property int step: 0
    readonly property bool onReview: wizard.step === wizard.steps.length - 1
    /// The rows of each step, what is being read, and what couldn't be.
    property var lists: ({ files: [], system: [], big: [], dupes: [], leftovers: [] })
    property var loading: ({})
    property var problems: ({})
    property bool dupesLooked: false
    property var marks: ({})
    property bool started: false
    /// The review step: the plan as confirmed, "" | "asking" | "running" | "done", and what
    /// each run said.
    property var plan: []
    property string phase: ""
    property var results: ({})
    property int at: -1
    readonly property var tally: Wizard.tally(wizard.lists, wizard.marks)

    /// A cleanup ran: everything the window shows about space is out of date.
    signal cleaned()
    signal openTab(string key)

    function set(name, key, value) {
        const copy = Object.assign({}, wizard[name]);
        copy[key] = value;
        wizard[name] = copy;
    }

    /// Runs a read; another part of the window may be running the same one, so it waits its turn.
    function read(key, command, args, rows, tries) {
        wizard.set("loading", key, true);
        wizard.commands.run(command, args, result => {
            if (result && result.error === "already running" && (tries || 0) < 240) {
                retry.createObject(wizard, { job: () => wizard.read(key, command, args, rows, (tries || 0) + 1) });
                return;
            }
            const out = rows(result);
            wizard.set("problems", key, out.problem || "");
            wizard.set("lists", key, out.rows);
            wizard.marks = Object.assign({}, wizard.marks, Wizard.firstMarks(out.rows));
            wizard.set("loading", key, false);
        });
    }

    function kinds(result, system) {
        const view = Overview.spaceView(result);
        return { rows: Wizard.kindRows(view.rows, system), problem: view.problem };
    }

    /// Reads everything again and forgets the marks.
    function start() {
        if (!wizard.commands || wizard.phase === "running")
            return;
        wizard.started = true;
        wizard.step = 0;
        wizard.phase = "";
        wizard.plan = [];
        wizard.results = ({});
        wizard.marks = ({});
        wizard.dupesLooked = false;
        wizard.lists = ({ files: [], system: [], big: [], dupes: [], leftovers: [] });
        wizard.read("files", "scan", [], r => wizard.kinds(r, false));
        wizard.read("system", "scan-system", [], r => wizard.kinds(r, true));
        wizard.read("big", "big", ["0"], r => {
            const view = Space.bigView(r);
            const env = Logic.envelope(r);
            return { rows: Wizard.bigRows(view.rows, env.data ? env.data.files : []), problem: view.problem };
        });
        wizard.read("leftovers", "orphans", [], r => {
            const env = Logic.envelope(r);
            return { rows: Wizard.leftoverRows(Apps.orphansList(env.data)), problem: env.data ? "" : (env.cli || env.error || "crumBS couldn't look for leftovers.") };
        });
    }

    function lookForDupes() {
        wizard.dupesLooked = true;
        wizard.read("dupes", "dupes", [], r => {
            const view = Storage.dupesView(r);
            return { rows: Wizard.dupeRows(view.groups), problem: view.problem };
        });
    }

    function go(to) {
        if (wizard.phase !== "" || to < 0 || to >= wizard.steps.length)
            return;
        wizard.step = to;
        if (wizard.onReview)
            wizard.plan = Wizard.plan(wizard.lists, wizard.marks);
    }

    function run() {
        const plan = Wizard.plan(wizard.lists, wizard.marks);
        if (plan.length === 0 || wizard.phase !== "")
            return;
        wizard.plan = plan;
        wizard.phase = "asking";
        wizard.commands.runPlan(plan, Wizard.question(plan, Logic.size), () => {
            wizard.at = 0;
            wizard.phase = "running";
        }, (i, result) => {
            const said = Logic.outcome(result);
            const env = Logic.envelope(result);
            wizard.set("results", i, {
                message: said.message || (said.failed ? "Something went wrong" : "Done"),
                failed: said.failed || env.code === 4,
                freed: env.data ? Logic.freedBy(env.data) : 0,
                detail: said.detail.concat(said.manual).slice(0, 6)
            });
            wizard.at = i + 1;
        }, cancelled => {
            if (cancelled) {
                wizard.phase = "";
                return;
            }
            wizard.phase = "done";
            wizard.cleaned();
        });
    }

    onVisibleChanged: if (wizard.visible && !wizard.started) wizard.start()

    Component {
        id: retry
        Timer {
            property var job
            interval: 500
            running: true
            onTriggered: {
                job();
                destroy();
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: Theme.pad
        spacing: Theme.pad * 0.75

        ColumnLayout {
            spacing: 2
            Layout.fillWidth: true
            Layout.maximumWidth: Theme.bodySize * 110
            Layout.alignment: Qt.AlignHCenter

            UqLabel {
                text: "Guided cleanup"
                font.pointSize: Theme.titleSize
                font.weight: Font.DemiBold
                Accessible.role: Accessible.Heading
            }
            UqLabel {
                text: "Mark what you want to clean, step by step. Nothing is removed until you confirm at the end."
                color: Theme.textMuted
                wrapMode: Text.Wrap
                Layout.fillWidth: true
            }
            // Where you are: every step, the one you are on in the accent colour.
            RowLayout {
                spacing: Theme.gap
                Layout.topMargin: Theme.gap
                Layout.fillWidth: true

                Repeater {
                    model: wizard.steps

                    PillButton {
                        required property var modelData
                        required property int index
                        objectName: "wizardStep-" + modelData.key
                        text: (index + 1) + "  " + modelData.title
                        primary: wizard.step === index
                        enabled: wizard.phase === ""
                        Accessible.description: wizard.step === index ? "This step" : ""
                        onClicked: wizard.go(index)
                        Layout.fillWidth: true
                    }
                }
            }
        }

        StackLayout {
            currentIndex: wizard.step
            Layout.fillWidth: true
            Layout.fillHeight: true

            Repeater {
                model: wizard.steps.slice(0, -1)

                WizardList {
                    required property var modelData
                    readonly property bool isDupes: modelData.key === "dupes"
                    title: modelData.title
                    intro: modelData.intro
                    rows: wizard.lists[modelData.key]
                    marks: wizard.marks
                    loading: wizard.loading[modelData.key] === true
                    problem: wizard.problems[modelData.key] || ""
                    actionText: isDupes ? (wizard.dupesLooked ? "Look again" : "Look for duplicates") : ""
                    emptyText: isDupes && !wizard.dupesLooked ? "Comparing your files can take a few minutes. Press Look for duplicates, or go on to the next step."
                        : "Nothing here to clean."
                    onMarked: (key, on) => wizard.set("marks", key, on)
                    onMarkedAll: on => {
                        const copy = Object.assign({}, wizard.marks);
                        for (const r of rows)
                            if (r.can)
                                copy[r.key] = on;
                        wizard.marks = copy;
                    }
                    onAction: wizard.lookForDupes()
                }
            }
            WizardReview {
                steps: wizard.plan
                phase: wizard.phase === "asking" ? "" : wizard.phase
                results: wizard.results
                at: wizard.at
            }
        }

        // What is marked so far, and the way on.
        RowLayout {
            spacing: Theme.gap
            Layout.fillWidth: true
            Layout.maximumWidth: Theme.bodySize * 110
            Layout.alignment: Qt.AlignHCenter

            UqLabel {
                objectName: "wizardTally"
                text: wizard.phase !== "" ? ""
                    : wizard.tally.count === 0 ? "Nothing marked yet"
                    : "Marked: " + Logic.plural(wizard.tally.count, "thing", "things") + ", about " + Logic.size(wizard.tally.bytes)
                color: Theme.textMuted
                elide: Text.ElideRight
                Layout.fillWidth: true
            }
            PillButton {
                objectName: "wizardBack"
                text: "Back"
                visible: wizard.phase === "" && wizard.step > 0
                onClicked: wizard.go(wizard.step - 1)
            }
            PillButton {
                objectName: "wizardNext"
                text: "Next"
                primary: true
                visible: wizard.phase === "" && !wizard.onReview
                onClicked: wizard.go(wizard.step + 1)
            }
            PillButton {
                objectName: "wizardRun"
                text: "Clean up now"
                primary: true
                danger: wizard.plan.some(s => s.forGood)
                visible: wizard.phase === "" && wizard.onReview
                enabled: wizard.plan.length > 0
                onClicked: wizard.run()
            }
            PillButton {
                text: "See History"
                visible: wizard.phase === "done"
                onClicked: wizard.openTab("history")
            }
            PillButton {
                objectName: "wizardAgain"
                text: "Start again"
                primary: true
                visible: wizard.phase === "done"
                onClicked: wizard.start()
            }
        }
    }
}
