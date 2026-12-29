// The `ctx` the Settings page's sections are written against (uQ's docs/settings-pages.md), for
// this window: it runs only the commands of page.toml, with arguments that match their patterns,
// asks each command's own question first, and answers later (never during the call).
import QtQuick
import Crumbs.Host
import "toml.mjs" as Toml

QtObject {
    id: cmds

    /// Asks a question: `ask(text, callback(yes))`. Set by the window (ConfirmDialog).
    property var asker: null
    /// "" when page.toml was read, else why not.
    property string problem: ""
    /// id -> {argv, patterns, confirm, timeout, files}
    property var table: ({})
    property var running: ({})
    property var pending: ({})
    property var watches: ({})
    property int nextWatch: 0
    /// How many commands are running: the window's "working" mark.
    property int active: 0

    readonly property var ctx: ({
            theme: Theme,
            command: {
                run: (id, args, callback) => cmds.run(id, args, callback),
                watch: (id, callback) => cmds.watch(id, callback),
                unwatch: handle => cmds.unwatch(handle)
            }
        })

    property bool loaded: false
    /// A plan (runPlan) is being asked about or is running.
    property bool planning: false

    /// Reads page.toml once. The window calls it before it asks for anything.
    function ensure() {
        if (!cmds.loaded)
            cmds.load(Host.commandTable());
    }

    /// The commands of page.toml, then the guided cleanup's own (gui/wizard.toml).
    function load(text) {
        cmds.loaded = true;
        const out = {};
        try {
            for (const source of [text, Host.ownCommands()]) {
                for (const c of Toml.parseToml(source).command || []) {
                    if (typeof c.id !== "string" || !Array.isArray(c.argv) || c.argv.length < 2 || c.id in out)
                        throw new Error("a command without id or argv, or listed twice");
                    out[c.id] = {
                        // The fixed arguments as written; only the program is the one found here.
                        argv: [Host.program].concat(c.argv.slice(1)),
                        patterns: (c.args || []).map(a => new RegExp(a.pattern)),
                        // How many times the last argument may be given (wizard.toml).
                        repeat: c.repeat > 1 && (c.args || []).length > 0 ? c.repeat : 1,
                        confirm: typeof c.confirm === "string" ? c.confirm : "",
                        timeout: c.timeout_ms > 0 ? c.timeout_ms : 10000,
                        files: c.watch && Array.isArray(c.watch.files) ? c.watch.files : []
                    };
                }
            }
            cmds.problem = Object.keys(out).length > 0 ? "" : "page.toml lists no commands.";
        } catch (e) {
            cmds.problem = "page.toml couldn't be read: " + e.message;
        }
        cmds.table = out;
    }

    /// "" when `list` is what the command `c` takes: every argument a string that matches its
    /// pattern and is no option, the last one given up to `repeat` times and never twice the same.
    function argsProblem(c, list) {
        if (!c)
            return "unknown command";
        const n = c.patterns.length;
        if (list.length < n || list.length > n - 1 + c.repeat)
            return "wrong arguments";
        for (let i = 0; i < list.length; i++) {
            if (typeof list[i] !== "string" || list[i].charAt(0) === "-" || !c.patterns[Math.min(i, n - 1)].test(list[i]))
                return "wrong arguments";
            if (i >= n && list.indexOf(list[i]) < i)
                return "wrong arguments";
        }
        return "";
    }

    function later(callback, result) {
        if (typeof callback === "function")
            Qt.callLater(() => callback(result));
    }

    function run(id, args, callback) {
        cmds.ensure();
        const c = cmds.table[id];
        const list = Array.isArray(args) ? args : [];
        const problem = cmds.argsProblem(c, list);
        if (problem !== "")
            return cmds.later(callback, { error: problem });
        if (cmds.running[id] === true)
            return cmds.later(callback, { error: "already running" });
        if (c.confirm === "")
            return cmds.start(id, c, list, callback);
        if (!cmds.asker)
            return cmds.later(callback, { error: "Cancelled", cancelled: true });
        // Held from the question on, so a second click can't queue the same change twice.
        cmds.running[id] = true;
        cmds.asker.ask(c.confirm.replace("%s", list.length > 0 ? list[0] : ""), yes => {
            delete cmds.running[id];
            if (yes)
                cmds.start(id, c, list, callback);
            else
                cmds.later(callback, { error: "Cancelled", cancelled: true });
        });
    }

    /// Several changes behind one question (the guided cleanup): `steps` are {command, args}.
    /// Every step is checked before the question is asked; after a yes they run one after the
    /// other (`started()` first, `each(index, result)` after every one), then `done(cancelled)`.
    /// A no runs nothing.
    function runPlan(steps, question, started, each, done) {
        cmds.ensure();
        const bad = steps.length === 0 || steps.some(s => cmds.argsProblem(cmds.table[s.command], s.args) !== ""
            || cmds.table[s.command].confirm === "");
        if (bad || !cmds.asker || cmds.planning)
            return cmds.later(done, true);
        cmds.planning = true;
        const next = i => {
            if (i >= steps.length) {
                cmds.planning = false;
                return done(false);
            }
            const s = steps[i];
            if (cmds.running[s.command] === true) {
                each(i, { error: "already running" });
                return next(i + 1);
            }
            cmds.start(s.command, cmds.table[s.command], s.args, result => {
                each(i, result);
                // After the answer has been handled, like every other answer here.
                Qt.callLater(() => next(i + 1));
            });
        };
        cmds.asker.ask(question, yes => {
            if (yes) {
                started();
                return next(0);
            }
            cmds.planning = false;
            cmds.later(done, true);
        });
    }

    function start(id, c, list, callback) {
        cmds.running[id] = true;
        cmds.active++;
        const token = Host.runner.start(c.argv.concat(list), c.timeout);
        cmds.pending[token] = { id: id, callback: callback };
    }

    function firstLine(text) {
        const line = String(text).split("\n").find(l => l.trim() !== "");
        return line ? line.trim().slice(0, 300) : "";
    }

    function finished(token, code, out, err, failure) {
        const job = cmds.pending[token];
        if (!job)
            return;
        delete cmds.pending[token];
        delete cmds.running[job.id];
        cmds.active--;
        let result;
        if (failure !== "") {
            result = { error: "crumbs didn't finish: " + failure + "." };
        } else {
            let output = out;
            let parsed = true;
            try {
                output = JSON.parse(out);
            } catch (e) {
                parsed = false;
            }
            if (code === 0)
                result = parsed ? { code: 0, output: output } : { error: "crumbs gave an answer that isn't JSON." };
            else
                result = { code: code, error: ("exit code " + code + ": " + cmds.firstLine(err)).trim(), output: output };
        }
        if (typeof job.callback === "function")
            job.callback(result);
    }

    /// Runs a read now and again whenever one of its `watch` files changes.
    function watch(id, callback) {
        const c = cmds.table[id];
        const handle = ++cmds.nextWatch;
        if (c && c.patterns.length === 0 && c.confirm === "") {
            cmds.watches[handle] = { id: id, callback: callback };
            for (const f of c.files)
                Host.follow(f);
        }
        cmds.run(id, [], callback);
        return handle;
    }

    function unwatch(handle) {
        delete cmds.watches[handle];
    }

    property Connections fromRunner: Connections {
        target: Host.runner
        function onFinished(token, code, out, err, failure) {
            cmds.finished(token, code, out, err, failure);
        }
    }
    property Connections fromFiles: Connections {
        target: Host
        function onFilesChanged() {
            for (const h in cmds.watches)
                cmds.run(cmds.watches[h].id, [], cmds.watches[h].callback);
        }
    }

    Component.onCompleted: cmds.ensure()
}
