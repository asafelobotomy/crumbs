.pragma library
.import "logic.js" as Logic
.import "uq-page.js" as UqPage
// The Storage and cleanup page's Preferences tab (`crumbs config`): the settings in plain words,
// their defaults, and the changes that switch a kind of file on or off. No Qt calls, so Node can
// test it (tests/uq/). Shared helpers and the patterns are in logic.js.

var NUMBER_KEYS = Logic.NUMBER_KEYS;
/// The lists of folders and patterns; the two category lists are the switches.
var FOLDER_KEYS = ["protect", "exclude", "appimage_dirs", "project_dirs"];
var clip = Logic.clip;
var number = Logic.number;

var KEY_TEXT = {
    "temp_age_days": { label: "Temporary files count as old after", icon: "chronometer", unit: "days", one: "day", min: 1, max: 3650 },
    "log_age_days": { label: "Log files count as old after", icon: "text-x-log", unit: "days", one: "day", min: 1, max: 3650 },
    "build_age_days": { label: "Build folders count as old after", icon: "run-build", unit: "days", one: "day", min: 1, max: 3650 },
    "history_age_days": { label: "AI coding chats count as old after", icon: "chronometer", unit: "days", one: "day", min: 1, max: 3650 },
    "upkeep_trash_days": { label: "Empty trash older than", icon: "user-trash", unit: "days", one: "day", min: 1, max: 3650 },
    "upkeep_cache_days": { label: "Clear caches unused for", icon: "folder-temp", unit: "days", one: "day", min: 1, max: 3650 },
    "low_space_percent": { label: "Almost full means less than", icon: "drive-harddisk", unit: "% free", one: "% free", min: 1, max: 90 },
    "snapshots_keep": { label: "System snapshots to keep", icon: "document-open-recent", unit: "", one: "", min: 1, max: 1000 },
    "pkg_cache_keep": { label: "Versions of each package to keep", icon: "package-x-generic", unit: "", one: "", min: 0, max: 100 },
    "journal_max": { label: "Keep system logs under", icon: "view-list-text", unit: "", one: "", min: 1, max: 99999 },
    "protect": { label: "Never touch these folders", icon: "security-high", help: "crumBS never offers anything inside them.", placeholder: "~/folder" },
    "exclude": { label: "Leave out of cleanups", icon: "view-filter", help: "Folders a cleanup skips. A * stands for any name and ** for any folders between, like ~/.cache/*/logs.", placeholder: "~/folder, or a pattern like ~/.cache/*-tmp" },
    "appimage_dirs": { label: "Where your AppImages are", icon: "application-x-executable", help: "Folders crumBS looks in for AppImages, besides the usual ones.", placeholder: "~/folder" },
    "project_dirs": { label: "Where your projects are", icon: "folder-development", help: "Folders searched for build folders. Adding one replaces the usual ones.", placeholder: "~/folder" }
};

/// What each kind of file is, in one line, and its icon.
var KIND_TEXT = {
    "cache": { icon: "folder-temp", help: "What apps keep to start and load faster. They make it again." },
    "thumbnails": { icon: "image-x-generic", help: "Small previews of your pictures and videos. They are drawn again when needed." },
    "trash": { icon: "user-trash", help: "What you already threw away, on every drive. A plain cleanup never empties it." },
    "temp": { icon: "document-open-recent", help: "Your own files left in the temporary folder." },
    "browser-cache": { icon: "internet-web-browser", help: "Pages and pictures your browsers keep. You stay signed in." },
    "dev-cache": { icon: "applications-development", help: "What Cargo, npm, Bun, pip, Gradle, Go and others downloaded. The next build downloads it again." },
    "flatpak-unused": { icon: "flatpak-discover", help: "Shared parts no Flatpak app of yours uses any more." },
    "appimage-old": { icon: "application-x-executable", help: "Older versions beside a newer one of the same AppImage." },
    "logs": { icon: "text-x-log", help: "Log files your apps have not touched for a while." },
    "aur-build": { icon: "package-x-generic", help: "What building packages leaves behind." },
    "app-cache": { icon: "applications-internet", help: "Caches of apps built on a browser, like Discord, VS Code and Claude. Your settings stay." },
    "containers": { icon: "folder-image", help: "Podman and Docker images, stopped containers, volumes and the build cache. Only images nothing uses are picked for you." },
    "ai-models": { icon: "applications-science", help: "Versions of Hugging Face models a newer one replaced, and downloads that never finished. Current models stay." },
    "game-cache": { icon: "applications-games", help: "What Steam prepares so games run smoothly. Only those of removed games are picked for you." },
    "game-data": { icon: "input-gaming", help: "The Windows folder Steam keeps for each game you removed. It can hold saved games, so none is picked for you." },
    "build-output": { icon: "run-build", help: "What builds leave in your projects. The next build makes it again, which can take a while." },
    "agent-history": { icon: "dialog-messages", help: "Sessions of Claude Code and Codex you have not used for a while. Settings, memory and sign-ins stay." },
    "pkg-cache": { icon: "package-x-generic", help: "Downloaded packages, except the newest versions of each." },
    "orphan-pkgs": { icon: "edit-delete", help: "Packages that came with something you no longer have." },
    "journal": { icon: "view-list-text", help: "The system's log, down to the size below." },
    "coredumps": { icon: "tools-report-bug", help: "What the system saved when a program crashed." },
    "system-temp": { icon: "document-open-recent", help: "Old files in the system's temporary folders." },
    "flatpak-unused-system": { icon: "flatpak-discover", help: "Shared parts no Flatpak app of any user needs." },
    "snapshots": { icon: "document-save", help: "Older Timeshift and snapper snapshots, except the newest ones and those you made yourself." }
};
/// Switched off until you say otherwise.
var OFF_BY_DEFAULT = ["dev-cache", "build-output", "agent-history"];
/// These run only when `categories_on` names them.
var ONLY_WHEN_ON = ["build-output", "agent-history"];
/// The numbers that sit with their own switch, not among the ages and limits.
var UPKEEP_KEYS = ["upkeep_trash_days", "upkeep_cache_days"];
var LIMIT_KEYS = NUMBER_KEYS.filter(k => k !== "low_space_percent" && UPKEEP_KEYS.indexOf(k) < 0);

function kindIcon(category) {
    return KIND_TEXT[category] ? KIND_TEXT[category].icon : "folder";
}

/// The kinds of files as rows for the switches: `system` picks the system's or yours.
function kinds(system) {
    return (system ? Logic.SYSTEM : Logic.USER_FOR_GOOD.concat(Logic.USER_TRASH)).map(c => ({
        category: c,
        label: Logic.categoryLabel(c),
        icon: kindIcon(c),
        help: (KIND_TEXT[c] ? KIND_TEXT[c].help : "")
            + (OFF_BY_DEFAULT.indexOf(c) >= 0 ? " Off unless you switch it on." : "")
            + (Logic.OPT_IN_SYSTEM.indexOf(c) >= 0 ? " Cleaned only when you press its own button." : "")
    }));
}

/// "1536M" as {count: 1536, unit: "MB"}: what the size row edits. Sizes under a megabyte round up.
function sizeParts(text) {
    var m = /^([0-9]{1,15})([KMGT]?)$/.exec(typeof text === "string" ? text : "");
    if (!m)
        return { count: 500, unit: "MB" };
    var n = parseInt(m[1], 10);
    if (m[2] === "G")
        return { count: n, unit: "GB" };
    if (m[2] === "T")
        return { count: n * 1024, unit: "GB" };
    if (m[2] === "M")
        return { count: n, unit: "MB" };
    return { count: Math.max(1, Math.ceil(n / (m[2] === "K" ? 1024 : 1048576))), unit: "MB" };
}

/// The value `config set journal_max` takes for a count and "MB" or "GB".
function sizeValue(count, unit) {
    return String(count) + (unit === "GB" ? "G" : "M");
}

/// "7 days", "3" or "500 MB".
function valueText(key, value) {
    if (key === "journal_max") {
        var p = sizeParts(value);
        return p.count + " " + p.unit;
    }
    var t = KEY_TEXT[key];
    return value + (t.unit !== "" ? " " + (value === 1 ? t.one : t.unit) : "");
}

function strings(list, limit) {
    return (Array.isArray(list) ? list : []).filter(e => typeof e === "string").slice(0, Logic.ROW_LIMIT).map(e => clip(e, limit || 300));
}

/// Under an empty folder list: what applies then. `folders` are the ones that exist.
function emptyNote(key, folders) {
    if (key === "project_dirs")
        return folders.length > 0 ? "Using the usual folders: " + folders.join(", ") : "None of the usual project folders are here.";
    if (key === "appimage_dirs")
        return folders.length > 0 ? "Looking in the usual folders: " + folders.join(", ") : "None of the usual folders are here.";
    return "None yet.";
}

/// The settings in a `config show` answer. `numbers` and `lists` are keyed by setting, so a row
/// can follow its own; `changed` counts what differs from the defaults.
function configView(result) {
    var env = Logic.envelope(result);
    var view = { problem: "", path: "", numbers: {}, lists: {}, off: [], on: [], changed: 0 };
    var values = env.data && Logic.isObject(env.data.values) ? env.data.values : null;
    if (values === null) {
        view.problem = env.cli || env.error || "crumBS gave an answer this page can't read.";
        return view;
    }
    var defaults = Logic.isObject(env.data.defaults) ? env.data.defaults : {};
    var looks = Logic.isObject(env.data.looks_in) ? env.data.looks_in : {};
    view.path = clip(env.data.path, 300);
    for (var i = 0; i < NUMBER_KEYS.length; i++) {
        var k = NUMBER_KEYS[i];
        var read = v => k === "journal_max" ? (typeof v === "string" ? clip(v, 20) : null) : (number(v) === null ? null : Math.floor(v));
        var value = read(values[k]);
        var preset = read(defaults[k]);
        var known = value !== null ? value : (preset !== null ? preset : (k === "journal_max" ? "500M" : KEY_TEXT[k].min));
        var differs = preset !== null && preset !== known;
        view.numbers[k] = { value: known, changed: differs, defaultText: preset !== null ? valueText(k, preset) : "" };
        view.changed += differs ? 1 : 0;
    }
    for (var j = 0; j < FOLDER_KEYS.length; j++) {
        var key = FOLDER_KEYS[j];
        var entries = strings(values[key]);
        view.lists[key] = { entries: entries, note: emptyNote(key, strings(looks[key])) };
        view.changed += entries.length > 0 ? 1 : 0;
    }
    view.off = strings(values.categories_off);
    view.on = strings(values.categories_on);
    var all = kinds(false).concat(kinds(true));
    for (var n = 0; n < all.length; n++)
        if (categoryOn(all[n].category, view) !== onByDefault(all[n].category))
            view.changed++;
    return view;
}

/// Whether a plain `scan` and `clean` include `category`. A kind of ONLY_WHEN_ON runs only when
/// categories_on names it; the rest unless categories_off names them and categories_on doesn't.
function categoryOn(category, view) {
    var on = view && Array.isArray(view.on) ? view.on : [];
    var off = view && Array.isArray(view.off) ? view.off : [];
    if (ONLY_WHEN_ON.indexOf(category) >= 0)
        return on.indexOf(category) >= 0;
    return off.indexOf(category) < 0 || on.indexOf(category) >= 0;
}

/// The rows that aren't at their default, {the row's key: the default in words}, which Settings
/// marks: numbers, kinds of files, and the two jobs (`jobs`: {watch, upkeep}, each true, false or
/// null while it isn't known; both start off). The folder lists are yours to fill, so they aren't.
function changedRows(view, jobs) {
    var rows = [];
    if (view && view.problem === "") {
        for (var k in view.numbers)
            if (view.numbers[k].changed)
                rows.push({ id: "pref:" + k, value: true, "default": false, words: view.numbers[k].defaultText });
        kinds(false).concat(kinds(true)).forEach(function (kind) {
            rows.push({ id: "pref:category:" + kind.category, value: categoryOn(kind.category, view), "default": onByDefault(kind.category) });
        });
    }
    ["watch", "upkeep"].forEach(function (job) {
        rows.push({ id: "pref:" + job, value: !!jobs && jobs[job] === true, "default": false });
    });
    return UqPage.changedSettings(rows);
}

function onByDefault(category) {
    return OFF_BY_DEFAULT.indexOf(category) < 0;
}

/// The config changes that put a row of changedRows back (not the two jobs').
function resetSteps(row, view) {
    var kind = /^pref:category:(.+)$/.exec(row);
    if (kind)
        return categorySteps(kind[1], onByDefault(kind[1]), view);
    var key = row.replace(/^pref:/, "");
    return NUMBER_KEYS.indexOf(key) >= 0 ? [["config-reset", [key]]] : [];
}

/// The config changes, as [command, args] pairs in order, that switch `category` on or off.
function categorySteps(category, want, view) {
    var on = view && Array.isArray(view.on) ? view.on : [];
    var off = view && Array.isArray(view.off) ? view.off : [];
    var steps = [];
    if (want) {
        if (off.indexOf(category) >= 0)
            steps.push(["config-remove", ["categories_off", category]]);
        if (ONLY_WHEN_ON.indexOf(category) >= 0 && on.indexOf(category) < 0)
            steps.push(["config-add", ["categories_on", category]]);
    } else {
        if (on.indexOf(category) >= 0)
            steps.push(["config-remove", ["categories_on", category]]);
        if (ONLY_WHEN_ON.indexOf(category) < 0 && off.indexOf(category) < 0)
            steps.push(["config-add", ["categories_off", category]]);
    }
    return steps;
}

/// The one change that includes a switched-off `category` again, without having read the
/// settings: a kind of ONLY_WHEN_ON runs when listed on, the rest when not listed off.
function includeStep(category) {
    return ONLY_WHEN_ON.indexOf(category) >= 0 ? ["config-add", ["categories_on", category]] : ["config-remove", ["categories_off", category]];
}

/// The path of a folder picked in the file dialog, "" for anything that is not one here.
function folderPath(url) {
    var s = String(url);
    if (s.indexOf("file:///") !== 0)
        return "";
    try {
        return decodeURIComponent(s.slice(7));
    } catch (e) {
        return "";
    }
}
