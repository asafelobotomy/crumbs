.pragma library
.import "logic.js" as Logic

// The Storage and cleanup page's overview: its pie chart and what is in each category. No Qt
// calls, so Node can test it (tests/uq/). Shared helpers and the patterns are in logic.js.

var USER_TRASH = Logic.USER_TRASH;
var USER_FOR_GOOD = Logic.USER_FOR_GOOD;
var clip = Logic.clip;
var number = Logic.number;
var size = Logic.size;

// ---- a space section --------------------------------------------------------------------------

function emptyView() {
    return { rows: [], unavailable: "", switchedOff: [], problem: "", total: 0, totalText: "" };
}

/// What a space section shows for a `scan` (or `scan --system`) result: the rows to list, a
/// line for what isn't on this computer, a line for what crumbs has switched off, and a
/// `problem` when the answer couldn't be read.
function spaceView(result) {
    var env = Logic.envelope(result);
    var view = emptyView();
    if (!env.data || !Array.isArray(env.data.categories)) {
        view.problem = env.cli || env.error || "crumBS gave an answer this page can't read.";
        return view;
    }
    var unavailable = [];
    var off = [];
    var all = Logic.categories(env.data);
    for (var i = 0; i < all.length; i++) {
        if (all[i].skipped)
            off.push(all[i]);
        else if (all[i].unavailable !== null)
            unavailable.push(all[i].label);
        else
            view.rows.push(all[i]);
    }
    // How big each row is next to the biggest (for its bar), and the sum of them all.
    var biggest = 0;
    for (var r = 0; r < view.rows.length; r++) {
        view.total += view.rows[r].total;
        biggest = Math.max(biggest, view.rows[r].total);
    }
    for (var b = 0; b < view.rows.length; b++)
        view.rows[b].share = biggest > 0 ? view.rows[b].total / biggest : 0;
    view.totalText = view.total > 0 ? size(view.total) : "Nothing to free";
    if (unavailable.length > 0)
        view.unavailable = "Not on this computer: " + unavailable.join(", ");
    view.switchedOff = off;
    return view;
}

// ---- the overview's pie chart -------------------------------------------------------------

/// The slice colours, in the order slices take them (biggest first), for a light and a dark
/// theme; the last is the neutral grey of "Everything else". Checked for colour blindness with
/// the dataviz palette validator.
var PIE_COLORS = {
    light: ["#2a78d6", "#eb6834", "#1baf7a", "#eda100", "#e87ba4", "#008300", "#6250d6"],
    dark: ["#3987e5", "#d95926", "#199e70", "#c98500", "#d55181", "#0ca30c", "#9085e9"],
    otherLight: "#a3a29b",
    otherDark: "#6e6d66"
};
var PIE_SLICES = 7;

/// True for a light text colour ("#e0e0e0"), which means a dark theme.
function isLightColor(color) {
    var m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})/i.exec(typeof color === "string" ? color : "");
    if (!m)
        return false;
    var lum = 0.2126 * parseInt(m[1], 16) + 0.7152 * parseInt(m[2], 16) + 0.0722 * parseInt(m[3], 16);
    return lum > 140;
}

/// The slices of a space view's rows (spaceView): the biggest categories, each with its
/// share, angles (radians from the top, clockwise) and colour; past PIE_SLICES - 1 of them the
/// rest join one "Everything else" slice. Empty when nothing has a size.
function pieSlices(rows, dark) {
    var list = (Array.isArray(rows) ? rows : []).filter(r => r && number(r.total) !== null && r.total > 0);
    list.sort((a, b) => b.total - a.total);
    var total = 0;
    for (var i = 0; i < list.length; i++)
        total += list[i].total;
    var parts = list;
    if (list.length > PIE_SLICES) {
        var rest = 0;
        for (var j = PIE_SLICES - 1; j < list.length; j++)
            rest += list[j].total;
        parts = list.slice(0, PIE_SLICES - 1).concat([{ label: "Everything else", total: rest, other: true }]);
    }
    var colors = dark ? PIE_COLORS.dark : PIE_COLORS.light;
    var out = [];
    var at = 0;
    for (var k = 0; k < parts.length && total > 0; k++) {
        var share = parts[k].total / total;
        var pct = share * 100;
        out.push({
            label: clip(parts[k].label, 80),
            total: parts[k].total,
            sizeText: size(parts[k].total),
            percentText: pct < 1 ? "<1%" : Math.round(pct) + "%",
            share: share,
            start: at * 2 * Math.PI,
            end: (at + share) * 2 * Math.PI,
            color: parts[k].other === true ? (dark ? PIE_COLORS.otherDark : PIE_COLORS.otherLight) : colors[k]
        });
        at += share;
    }
    return out;
}

/// Which slice the point (x, y) is on, for a ring centred at (cx, cy) between radii `inner` and
/// `outer`, or -1.
function sliceAt(slices, x, y, cx, cy, inner, outer) {
    var dx = x - cx;
    var dy = y - cy;
    var r = Math.sqrt(dx * dx + dy * dy);
    if (r < inner || r > outer)
        return -1;
    var angle = Math.atan2(dx, -dy);
    if (angle < 0)
        angle += 2 * Math.PI;
    for (var i = 0; i < slices.length; i++)
        if (angle >= slices[i].start && angle < slices[i].end)
            return i;
    return -1;
}

// ---- what is in a category -----------------------------------------------------------------

var ITEM_ROWS = 40;

/// The rows of a category's "Show what's in it", biggest first: {path, name, sizeText, note,
/// command}. `command` is what cleans just that one, or null for a row that is not a folder or
/// file of yours (a container image, say). Past ITEM_ROWS the rest is one line, `more`.
function itemRows(category, items) {
    // A list that came through a QML property is no Array there.
    var list = items && typeof items.length === "number" ? items : [];
    var rows = [];
    for (var i = 0; i < list.length && rows.length < ITEM_ROWS; i++) {
        var it = list[i];
        if (!it || typeof it !== "object")
            continue;
        var path = typeof it.path === "string" && Logic.argProblem("item-trash", "path", it.path) === "" ? it.path : null;
        var command = null;
        if (path !== null && USER_TRASH.indexOf(category) >= 0)
            command = "item-trash";
        else if (path !== null && USER_FOR_GOOD.indexOf(category) >= 0)
            command = "item-for-good";
        else if (path === null && it.preselected !== true && Logic.argsProblem("item-by-label", [it.label, category]) === "")
            command = "item-by-label";
        rows.push({
            path: path,
            target: path !== null ? path : it.label,
            name: clip(typeof it.label === "string" && it.label !== "" ? it.label : it.path, 120),
            where: path !== null ? clip(homeShort(path), 300) : "",
            sizeText: size(it.size),
            note: [typeof it.note === "string" ? clip(it.note, 200) : "", sharedText(it.size_shared)].filter(t => t !== "").join(" · "),
            command: command
        });
    }
    return { rows: rows, more: list.length > rows.length ? "and " + (list.length - rows.length) + " more" : "" };
}

/// What a snapshot or a copy still holds, which cleaning up does not free yet, or "".
function sharedText(bytes) {
    return number(bytes) !== null && bytes > 0 ? size(bytes) + " more stays taken until older snapshots go" : "";
}

/// "/home/me/x" as "~/x".
function homeShort(path) {
    return path.replace(/^\/home\/[^/]+(?=\/|$)/, "~");
}

// ---- switched-off kinds ---------------------------------------------------------------------

/// The rows of the switched-off kinds: from `scan-off` once it is read (a kind that holds
/// nothing is left out then), before that by name alone.
function offRows(view, offView) {
    if (offView === null || offView.problem !== "")
        return view.switchedOff.map(r => Object.assign({}, r, { sizeText: "", itemsText: "" }));
    var names = view.switchedOff.map(r => r.category);
    return offView.rows.filter(r => names.indexOf(r.category) >= 0 && r.items > 0);
}

/// "1.5 GB" for a category one of `views` found something in, else "".
function foundText(category, views) {
    for (var i = 0; i < views.length; i++) {
        var row = views[i] ? views[i].rows.find(r => r.category === category) : undefined;
        if (row)
            return row.items > 0 ? row.sizeText : "";
    }
    return "";
}
