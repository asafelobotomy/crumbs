.pragma library
// The guided cleanup's own logic, with no Qt in it (gui/tests/wizard.test.mjs runs it in Node):
// the rows of each step from what the Settings page's logic already read, and the plan a set of
// marks becomes. Sizes stay numbers here; the window writes them out.

/// The steps in order: `key` names the step's rows.
var STEPS = [
    { key: "files", title: "Your files", intro: "Caches, the trash and old files in your home folder. What crumBS cleans by itself is already marked." },
    { key: "system", title: "System", intro: "Files of the whole system. These need your password once, at the end, and can't be put back." },
    { key: "big", title: "Big files", intro: "Your biggest files. A marked one goes to the trash." },
    { key: "dupes", title: "Duplicates", intro: "Files that are here more than once. For a marked file one copy stays and the others go to the trash." },
    { key: "leftovers", title: "Leftovers", intro: "What removed apps left behind. A marked one goes to the trash." },
    { key: "review", title: "Review", intro: "" }
];

function num(value) {
    return typeof value === "number" && isFinite(value) && value >= 0 ? value : 0;
}

/// The rows of a kinds step from a space view's rows (Overview.spaceView): one per kind that has
/// something in it. What crumBS holds back (in use, or worth a look) is not counted.
/// `system` rows are never marked for you.
function kindRows(rows, system) {
    var out = [];
    for (var i = 0; i < (rows || []).length; i++) {
        var r = rows[i];
        if (!r || typeof r.category !== "string" || !r.command || r.items === 0 || r.error)
            continue;
        var held = 0;
        if (r.held > 0)
            for (var j = 0; j < r.list.length; j++)
                if (r.list[j] && r.list[j].preselected === false)
                    held += num(r.list[j].size);
        var all = r.held === r.items;
        var bytes = Math.max(0, num(r.total) - held);
        out.push({
            key: "kind:" + r.category,
            label: r.label,
            detail: [r.how, r.heldText].filter(function (t) { return !!t; }).join(". "),
            bytes: bytes,
            sizeKnown: !(r.total === 0 && r.unknown > 0),
            can: !all,
            marked: !system && !all && (bytes > 0 || r.unknown > 0),
            command: r.command,
            category: r.category
        });
    }
    return out;
}

/// What can be marked first, each part in the order it came (biggest first).
function usableFirst(rows) {
    return rows.filter(function (r) { return r.can; }).concat(rows.filter(function (r) { return !r.can; }));
}

/// The big files crumBS may move (Space.bigView rows), with their sizes from the answer itself.
function bigRows(rows, files) {
    var sizes = {};
    for (var f = 0; f < (files || []).length; f++)
        if (files[f] && typeof files[f].path === "string")
            sizes[files[f].path] = num(files[f].size) + num(files[f].size_shared);
    var out = [];
    for (var i = 0; i < (rows || []).length; i++) {
        var r = rows[i];
        out.push({
            key: r.key,
            label: r.name,
            detail: r.detail,
            bytes: r.path ? num(sizes[r.path]) : 0,
            sizeText: r.sizeText,
            sizeKnown: true,
            can: !!r.path,
            marked: false,
            path: r.path
        });
    }
    return usableFirst(out);
}

/// One row per duplicated file (Storage.dupesView groups): the first copy stays.
function dupeRows(groups) {
    var out = [];
    for (var i = 0; i < (groups || []).length; i++) {
        var g = groups[i];
        var keep = g.copies[0];
        var pairs = [];
        for (var c = 1; c < g.copies.length; c++)
            if (g.copies[c].canTrash)
                pairs.push([g.copies[c].path, keep.path]);
        var others = g.copies.length - 1;
        out.push({
            key: g.key,
            label: g.name,
            detail: g.detail + (pairs.length > 0 ? ". Stays: " + keep.shown : ". In " + keep.folder + ", where crumBS leaves the copies to you"),
            bytes: others > 0 && pairs.length > 0 ? Math.round(num(g.extra) * pairs.length / others) : num(g.extra),
            sizeKnown: true,
            can: pairs.length > 0,
            marked: false,
            pairs: pairs
        });
    }
    return usableFirst(out);
}

/// The leftovers (Apps.orphansList rows).
function leftoverRows(rows) {
    var out = [];
    for (var i = 0; i < (rows || []).length; i++) {
        var r = rows[i];
        out.push({
            key: "left:" + r.path,
            label: r.shown,
            detail: r.reason || "",
            bytes: num(r.bytes),
            sizeKnown: r.bytes !== null,
            can: r.valid === true,
            marked: false,
            path: r.path
        });
    }
    return out;
}

/// The marks a fresh list starts with: {key: true} for the rows crumBS would clean by itself.
function firstMarks(rows) {
    var out = {};
    for (var i = 0; i < rows.length; i++)
        if (rows[i].marked && rows[i].can)
            out[rows[i].key] = true;
    return out;
}

function picked(rows, marks) {
    return (rows || []).filter(function (r) { return r.can && marks[r.key] === true; });
}

function sum(rows) {
    return rows.reduce(function (n, r) { return n + r.bytes; }, 0);
}

/// {count, bytes} of everything marked in `lists` ({files, system, big, dupes, leftovers}).
function tally(lists, marks) {
    var out = { count: 0, bytes: 0 };
    for (var k in lists) {
        var rows = picked(lists[k], marks);
        out.count += rows.length;
        out.bytes += sum(rows);
    }
    return out;
}

/// What the marks become: the commands to run in order, each with what it is called on the
/// review step. Kinds go in one run each way (so the system's ask for your password once); a
/// file, a copy and a leftover are one run each.
/// A step is {command, args, title, names, bytes, how, forGood, password}.
function plan(lists, marks) {
    var steps = [];
    var files = picked(lists.files, marks);
    var forGood = files.filter(function (r) { return r.command === "clean-for-good"; });
    var toTrash = files.filter(function (r) { return r.command === "clean"; });
    var system = picked(lists.system, marks).filter(function (r) { return r.command === "clean-system"; });
    var kinds = function (rows, command, title, how, good, password) {
        if (rows.length > 0)
            steps.push({
                command: command, args: rows.map(function (r) { return r.category; }), title: title,
                names: rows.map(function (r) { return r.label; }), bytes: sum(rows), how: how, forGood: good, password: password
            });
    };
    kinds(forGood, "wizard-clean-for-good", "Your files, deleted for good", "Deleted for good", true, false);
    kinds(toTrash, "wizard-clean", "Your files, to the trash", "Goes to the trash", false, false);
    kinds(system, "wizard-clean-system", "System", "Needs your password and can't be undone", true, true);
    var one = function (rows, title, command, args) {
        rows.forEach(function (r) {
            args(r).forEach(function (a) {
                steps.push({ command: command, args: a, title: title, names: [r.label], bytes: r.bytes / args(r).length, how: "Goes to the trash", forGood: false, password: false });
            });
        });
    };
    one(picked(lists.big, marks), "Big file", "big-trash", function (r) { return [[r.path]]; });
    one(picked(lists.dupes, marks), "Duplicate", "dupes-trash", function (r) { return r.pairs; });
    one(picked(lists.leftovers, marks), "Leftover", "orphan-trash", function (r) { return [[r.path]]; });
    return steps;
}

/// The review step's lines: the plan's steps with the same title put together.
function groups(steps) {
    var out = [];
    var at = {};
    for (var i = 0; i < steps.length; i++) {
        var s = steps[i];
        if (!(s.title in at)) {
            at[s.title] = out.length;
            out.push({ title: s.title, how: s.how, forGood: s.forGood, password: s.password, names: [], bytes: 0 });
        }
        var g = out[at[s.title]];
        for (var n = 0; n < s.names.length; n++)
            if (g.names.indexOf(s.names[n]) < 0)
                g.names.push(s.names[n]);
        g.bytes += s.bytes;
    }
    return out;
}

/// The one question before anything runs. `size` writes a number of bytes out.
function question(steps, size) {
    var g = groups(steps);
    var things = g.reduce(function (n, x) { return n + x.names.length; }, 0);
    var bytes = g.reduce(function (n, x) { return n + x.bytes; }, 0);
    var text = "Clean up " + things + (things === 1 ? " thing" : " things") + (bytes > 0 ? ", about " + size(bytes) : "") + "?";
    var good = g.filter(function (x) { return x.forGood && !x.password; });
    var root = g.filter(function (x) { return x.password; });
    var trash = g.filter(function (x) { return !x.forGood; });
    if (good.length > 0)
        text += " " + good[0].names.join(", ") + ": deleted for good.";
    if (root.length > 0)
        text += " " + root[0].names.join(", ") + ": for the whole system, needs your password and can't be undone.";
    if (trash.length > 0)
        text += (good.length + root.length > 0 ? " The rest goes" : " Everything goes") + " to the trash, and crumBS can put it back.";
    return text;
}
