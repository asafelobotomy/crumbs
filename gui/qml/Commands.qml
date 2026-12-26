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

    /// Reads page.toml once. The window calls it before it asks for anything.
    function ensure() {
        if (!cmds.loaded)
            cmds.load(Host.commandTable());
    }

    function load(text) {
        cmds.loaded = true;
        const out = {};
        try {
            const doc = Toml.parseToml(text);
            for (const c of doc.command || []) {
                if (typeof c.id !== "string" || !Array.isArray(c.argv) || c.argv.length < 2)
                    throw new Error("a command without id or argv");
                out[c.id] = {
                    // The fixed arguments as written; only the program is the one found here.
                    argv: [Host.program].concat(c.argv.slice(1)),
                    patterns: (c.args || []).map(a => new RegExp(a.pattern)),
                    confirm: typeof c.confirm === "string" ? c.confirm : "",
                    timeout: c.timeout_ms > 0 ? c.timeout_ms : 10000,
                    files: c.watch && Array.isArray(c.watch.files) ? c.watch.files : []
                };
            }
            cmds.problem = Object.keys(out).length > 0 ? "" : "page.toml lists no commands.";
        } catch (e) {
            cmds.problem = "page.toml couldn't be read: " + e.message;
        }
        cmds.table = out;
    }

    function later(callback, result) {
        if (typeof callback === "function")
            Qt.callLater(() => callback(result));
    }

    function run(id, args, callback) {
        cmds.ensure();
        const c = cmds.table[id];
        const list = Array.isArray(args) ? args : [];
        if (!c)
            return cmds.later(callback, { error: "unknown command" });
        if (list.length !== c.patterns.length)
            return cmds.later(callback, { error: "wrong arguments" });
        for (let i = 0; i < list.length; i++) {
            if (typeof list[i] !== "string" || list[i].charAt(0) === "-" || !c.patterns[i].test(list[i]))
                return cmds.later(callback, { error: "wrong arguments" });
        }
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
