.pragma library
.import "logic.js" as Logic
// The drives, the big files and the space advice of the Storage and cleanup page, from
// `crumbs drives`, `crumbs big` and `crumbs advice`. No Qt calls, so Node can test it (tests/uq/).

var clip = Logic.clip;
var number = Logic.number;
var size = Logic.size;

var UNREADABLE = "crumBS gave an answer this page can't read.";
/// Smaller filesystems (boot partitions) are not shown.
var DRIVE_FROM = 4000000000;

/// The choices of "Not opened for", as the days `crumbs big --unused` takes.
var UNUSED = [
    { days: 0, text: "Any time" },
    { days: 30, text: "A month" },
    { days: 180, text: "Six months" },
    { days: 365, text: "A year" }
];

var KINDS = {
    "video": { text: "Video", icon: "video-x-generic" },
    "disk-image": { text: "Disk image", icon: "media-optical" },
    "vm-disk": { text: "Virtual machine disk", icon: "computer" },
    "ai-model": { text: "AI model", icon: "applications-science" },
    "package": { text: "Package", icon: "package-x-generic" },
    "app": { text: "App", icon: "application-x-executable" },
    "archive": { text: "Archive", icon: "application-x-compressed-tar" },
    "file": { text: "File", icon: "text-x-generic" }
};

function list(env, key) {
    return env.data && Array.isArray(env.data[key]) ? env.data[key].filter(Logic.isObject) : null;
}

function problemOf(env) {
    return env.cli || env.error || UNREADABLE;
}

/// "/" as "This computer", "/run/media/me/USB" as "USB".
function driveName(mount) {
    var parts = String(mount).split("/").filter(p => p !== "");
    return parts.length === 0 ? "This computer" : clip(parts[parts.length - 1], 60);
}

/// The drives as {rows, problem}; a row is {mount, name, part, text, freeText, low}.
function drivesView(result) {
    var env = Logic.envelope(result);
    var drives = list(env, "drives");
    if (drives === null)
        return { rows: [], problem: problemOf(env) };
    var rows = [];
    for (var i = 0; i < drives.length && i < 20; i++) {
        var d = drives[i];
        var total = number(d.total);
        var used = number(d.used);
        if (typeof d.mount !== "string" || total === null || used === null || total < DRIVE_FROM)
            continue;
        rows.push({
            mount: clip(d.mount, 200),
            name: driveName(d.mount),
            part: Math.min(1, used / total),
            text: size(used) + " of " + size(total) + " used",
            freeText: size(d.available) + " free",
            low: d.low === true
        });
    }
    return { rows: rows, problem: "" };
}

/// "today", "3 days", "2 months" or "4 years".
function span(days) {
    var n = number(days);
    if (n === null)
        return "";
    n = Math.floor(n);
    if (n < 1)
        return "today";
    if (n < 60)
        return Logic.plural(n, "day", "days");
    if (n < 730)
        return Math.floor(n / 30) + " months";
    return Math.floor(n / 365) + " years";
}

function lastOpened(days) {
    var s = span(days);
    return s === "" ? "" : (s === "today" ? "opened today" : "not opened for " + s);
}

/// The folder a file is in: "/a/b/c.iso" is in "/a/b".
function folderOf(path) {
    var at = path.lastIndexOf("/");
    return at > 0 ? path.slice(0, at) : "/";
}

/// The address the file manager opens for the folder `path`.
function folderUrl(path) {
    return "file://" + path.split("/").map(encodeURIComponent).join("/");
}

/// "/home/me/x" as "~/x".
function homeShort(path) {
    return path.replace(/^\/home\/[^/]+(?=\/|$)/, "~");
}

/// The big files as {rows, summary, problem}; `path` is what `big-trash` takes, or null for a
/// file crumBS leaves to you.
function bigView(result) {
    var env = Logic.envelope(result);
    var files = list(env, "files");
    if (files === null)
        return { rows: [], summary: "", problem: problemOf(env) };
    var rows = [];
    for (var i = 0; i < files.length && i < Logic.ROW_LIMIT; i++) {
        var f = files[i];
        if (typeof f.path !== "string" || f.path.charAt(0) !== "/")
            continue;
        var kind = KINDS[f.kind] || KINDS.file;
        var folder = folderOf(f.path);
        var held = number(f.size_shared) || 0;
        var why = f.can_trash === true ? "" : (typeof f.why === "string" ? clip(f.why, 120) : "crumBS leaves this one to you");
        rows.push({
            key: "big:" + f.path,
            name: clip(f.path.slice(f.path.lastIndexOf("/") + 1), 120),
            icon: kind.icon,
            folder: folder,
            detail: [clip(homeShort(folder), 200), kind.text, lastOpened(f.unused_days), why].filter(t => t !== "").join(" · "),
            sizeText: size((number(f.size) || 0) + held),
            path: f.can_trash === true && Logic.argProblem("big-trash", "path", f.path) === "" ? f.path : null
        });
    }
    var found = number(env.data.found) || 0;
    var summary = found === 0 ? "No big files found." : Logic.plural(found, "file", "files") + " of " + size(env.data.min) + " or more, " + size(env.data.total) + " together";
    if (found > rows.length && rows.length > 0)
        summary += ". The biggest " + rows.length + " are below.";
    return { rows: rows, summary: summary, problem: "" };
}

/// The advice as {rows, problem}; `folder` is what "Show in folder" opens, or "".
function adviceView(result) {
    var env = Logic.envelope(result);
    var advice = list(env, "advice");
    if (advice === null)
        return { rows: [], problem: problemOf(env) };
    return {
        rows: advice.slice(0, 20).map(a => ({
            title: clip(a.title, 120),
            detail: clip(a.detail, 400),
            sizeText: number(a.bytes) === null ? "" : size(a.bytes),
            where: typeof a.path === "string" ? clip(homeShort(a.path), 200) : "",
            folder: typeof a.path === "string" && a.path.charAt(0) === "/" ? folderOf(a.path) : "",
            command: typeof a.command === "string" ? clip(a.command, 300) : ""
        })),
        problem: ""
    };
}

/// Whether the low-space warning is on: true, false, or null when that can't be told here.
function watchOn(result) {
    var env = Logic.envelope(result);
    return env.data && typeof env.data.enabled === "boolean" ? env.data.enabled : null;
}
