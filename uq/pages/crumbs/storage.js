.pragma library
.import "logic.js" as Logic
.import "space.js" as Space
// The folder map, the duplicates and the automatic cleanup of the Storage and cleanup page, from
// `crumbs map`, `crumbs dupes` and `crumbs upkeep`. No Qt calls, so Node can test it (tests/uq/).

var clip = Logic.clip;
var number = Logic.number;
var size = Logic.size;

/// A change smaller than this is not worth a word.
var CHANGE_FROM = 1000000;
var FOLDER_ROWS = 60;

function nameOf(path) {
    return clip(path.slice(path.lastIndexOf("/") + 1), 120);
}

function isPath(value) {
    return typeof value === "string" && value.charAt(0) === "/";
}

// ---- folders ---------------------------------------------------------------------------------

/// The places to look at: the home folder and every drive but the system's own.
function places(drives) {
    var list = drives && typeof drives.length === "number" ? drives : [];
    var out = [{ text: "Home folder", path: "~" }];
    for (var i = 0; i < list.length; i++)
        if (list[i].mount !== "/" && Logic.argProblem("map", "path", list[i].mount) === "")
            out.push({ text: list[i].name, path: list[i].mount });
    return out;
}

/// "21 December" for a time crumBS wrote.
function dayText(text) {
    var m = /^\d{4}-(\d{2})-(\d{2})T/.exec(typeof text === "string" ? text : "");
    var months = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    var month = m ? months[Number(m[1]) - 1] : undefined;
    return month ? Number(m[2]) + " " + month : "";
}

/// "+1.2 GB", "−300.0 MB", or "" when it is about the same or not known.
function changeText(now, before) {
    var b = number(before);
    if (b === null || Math.abs(now - b) < CHANGE_FROM)
        return "";
    return now > b ? "+" + size(now - b) : "−" + size(b - now);
}

/// A `map` answer as {root, folders, since, grew, problem, note}; `folders` is by path.
function mapView(result) {
    var env = Logic.envelope(result);
    var view = { root: "", folders: {}, since: "", grew: [], problem: "", note: "" };
    var list = Space.list(env, "folders");
    if (list === null || !isPath(env.data.root)) {
        view.problem = Space.problemOf(env);
        return view;
    }
    view.root = env.data.root;
    view.since = dayText(env.data.since);
    for (var i = 0; i < list.length; i++) {
        var f = list[i];
        if (isPath(f.path) && number(f.size) !== null)
            view.folders[f.path] = { path: f.path, size: f.size, files: number(f.files) || 0, before: number(f.before) };
    }
    var grew = Array.isArray(env.data.grew) ? env.data.grew : [];
    for (var g = 0; g < grew.length && g < 20; g++) {
        var at = Logic.has(view.folders, grew[g]) ? view.folders[grew[g]] : null;
        if (at !== null)
            view.grew.push({ path: at.path, name: clip(Space.homeShort(at.path), 200), change: changeText(at.size, at.before), sizeText: size(at.size) });
    }
    if (view.since === "")
        view.note = "crumBS wrote down today's sizes. From tomorrow it can say which folders grew.";
    else if (view.grew.length === 0)
        view.note = "No folder grew by 100 MB or more since " + view.since + ".";
    var unread = number(env.data.unread) || 0;
    if (unread > 0)
        view.note += " " + Logic.plural(unread, "folder", "folders") + " couldn't be read.";
    return view;
}

/// What is right in the folder `path`, biggest first: folders, then the files and the folders too
/// small to list, each as one line. A row is {path, name, sizeText, change, part, opens}.
function folderRows(view, path) {
    var here = Logic.has(view.folders, path) ? view.folders[path] : null;
    if (here === null)
        return [];
    var all = Object.keys(view.folders).map(k => view.folders[k]);
    var parents = {};
    for (var i = 0; i < all.length; i++)
        parents[Space.folderOf(all[i].path)] = true;
    var inside = all.filter(f => f.path !== path && Space.folderOf(f.path) === path).sort((a, b) => b.size - a.size).slice(0, FOLDER_ROWS);
    var rest = here.size - here.files;
    var row = (p, name, bytes, change, opens) => ({
        path: p,
        name: name,
        sizeText: size(bytes),
        change: change,
        part: here.size > 0 ? Math.min(1, bytes / here.size) : 0,
        opens: opens
    });
    var rows = [];
    for (var j = 0; j < inside.length; j++) {
        rest -= inside[j].size;
        rows.push(row(inside[j].path, nameOf(inside[j].path), inside[j].size, changeText(inside[j].size, inside[j].before), parents[inside[j].path] === true));
    }
    if (here.files >= CHANGE_FROM)
        rows.push(row("", "Files right in this folder", here.files, "", false));
    if (rest >= CHANGE_FROM)
        rows.push(row("", "Smaller folders", rest, "", false));
    return rows;
}

/// The way from the root to `path`, as {name, path} for each step.
function crumbsTo(view, path, rootName) {
    var out = [{ name: rootName, path: view.root }];
    if (path === view.root || path.indexOf(view.root) !== 0)
        return out;
    var at = view.root === "/" ? "" : view.root;
    var parts = path.slice(at.length).split("/").filter(p => p !== "");
    for (var i = 0; i < parts.length; i++) {
        at += "/" + parts[i];
        out.push({ name: clip(parts[i], 60), path: at });
    }
    return out;
}

// ---- duplicates --------------------------------------------------------------------------------

function groupView(g) {
    var copies = (Array.isArray(g.copies) ? g.copies : []).filter(c => Logic.isObject(c) && isPath(c.path)).slice(0, 50);
    if (copies.length < 2)
        return null;
    var fine = p => Logic.argProblem("dupes-share", "path", p) === "";
    return {
        key: "dupes:" + copies[0].path,
        name: nameOf(copies[0].path),
        extra: number(g.extra) || 0,
        saves: number(g.share_saves) || 0,
        detail: Logic.plural(copies.length, "copy", "copies") + " of " + size(g.len),
        share: g.can_share === true && fine(copies[0].path) ? copies[0].path : "",
        copies: copies.map((c, i) => {
            // The copy that stays: any other one will do, crumBS compares the two.
            var keep = copies[i === 0 ? 1 : 0].path;
            return {
                path: c.path,
                shown: clip(Space.homeShort(c.path), 300),
                folder: Space.folderOf(c.path),
                keep: keep,
                shares: c.shares === true,
                canTrash: c.can_trash === true && fine(c.path) && fine(keep)
            };
        })
    };
}

function totals(view) {
    view.saves = view.groups.reduce((sum, g) => sum + (g.share !== "" ? g.saves : 0), 0);
    view.shares = view.groups.some(g => g.share !== "");
    return view;
}

/// A `dupes` answer as {groups, summary, saves, shares, problem}. `saves` is what storing every
/// group once frees, and `shares` whether any can be.
function dupesView(result) {
    var env = Logic.envelope(result);
    var list = Space.list(env, "groups");
    if (list === null)
        return { groups: [], summary: "", saves: 0, shares: false, problem: Space.problemOf(env) };
    var groups = list.slice(0, Logic.ROW_LIMIT).map(groupView).filter(g => g !== null);
    var found = number(env.data.found) || 0;
    var summary = found === 0 ? "No file of 1 MB or more is here twice."
        : Logic.plural(found, "file is", "files are") + " here more than once. The extra copies take " + size(env.data.extra) + ".";
    if (found > groups.length && groups.length > 0)
        summary += " The biggest " + groups.length + " are below.";
    return totals({ groups: groups, summary: summary, problem: "" });
}

/// `view` after the copy `path` went to the trash.
function withoutCopy(view, path) {
    var groups = view.groups.map(g => {
        var left = g.copies.filter(c => c.path !== path);
        if (left.length === g.copies.length)
            return g;
        return left.length < 2 ? null : Object.assign({}, g, {
            detail: g.detail.replace(/^\S+ \S+/, Logic.plural(left.length, "copy", "copies")),
            share: g.share === "" ? "" : left[0].path,
            // One copy less to store; the rest are the same size.
            saves: Math.round(g.saves * (left.length - 1) / (g.copies.length - 1)),
            copies: left.map((c, i) => Object.assign({}, c, { keep: left[i === 0 ? 1 : 0].path }))
        });
    });
    return totals(Object.assign({}, view, { groups: groups.filter(g => g !== null) }));
}

/// `view` after the group `key` was stored once.
function withoutGroup(view, key) {
    return totals(Object.assign({}, view, { groups: view.groups.filter(g => g.key !== key) }));
}

function worked(result) {
    return Logic.envelope(result).ok;
}

// ---- automatic cleanup ---------------------------------------------------------------------------

/// An `upkeep` answer as {on, last, note, problem}; `on` is null when it can't be told.
function upkeepView(result) {
    var env = Logic.envelope(result);
    if (!env.data || typeof env.data.enabled !== "boolean")
        return { on: null, last: "", note: "", problem: env.cli || "crumBS can't tell whether this is on." };
    var last = Logic.isObject(env.data.last) ? env.data.last : null;
    var day = last ? dayText(last.time) : "";
    var note = env.data.tracks_use === false ? "Only the trash for now: this drive doesn't record when files are opened, so crumBS can't tell which caches are unused." : "";
    return { on: env.data.enabled, last: day === "" ? "" : "Last freed " + size(last.freed) + " on " + day + ".", note: note, problem: "" };
}
