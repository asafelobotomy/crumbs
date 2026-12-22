// Node tests for the folder map, the duplicates and the automatic cleanup (storage.js).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { loadLogic } from "./load-logic.mjs";
import { parseToml } from "./toml-lite.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const pageDir = join(here, "..", "..", "uq", "pages", "crumbs");
const S = loadLogic(join(pageDir, "storage.js"));
const L = loadLogic(join(pageDir, "logic.js"));
const O = loadLogic(join(pageDir, "overview.js"));
const manifest = parseToml(readFileSync(join(pageDir, "page.toml"), "utf8"));
const ok = (name) => ({ code: 0, output: JSON.parse(readFileSync(join(here, "fixtures", `${name}.json`), "utf8")) });
const failed = { code: 1, output: { schema_version: 1, command: "x", data: null, errors: [{ source: "cli", message: "it broke" }] } };

test("the commands behind the new tabs", () => {
  const tail = (id) => manifest.command.find((c) => c.id === id).argv.slice(1).join(" ");
  assert.equal(tail("map"), "map --json");
  assert.equal(tail("dupes"), "dupes --limit 100 --json");
  assert.equal(tail("dupes-share"), "dupes --yes --json --share");
  assert.equal(tail("dupes-share-all"), "dupes --share-all --yes --json");
  assert.equal(tail("dupes-trash"), "dupes --yes --json --trash");
  assert.equal(tail("item-by-label"), "clean --yes --json --item");
  assert.deepEqual(["status", "on", "off"].map((s) => tail(`upkeep-${s}`)), ["upkeep --status --json", "upkeep --enable --json", "upkeep --disable --json"]);
});

test("places: home, then every drive but the system's", () => {
  const drives = [{ mount: "/", name: "This computer" }, { mount: "/mnt/storage", name: "storage" }];
  assert.deepEqual(S.places(drives), [{ text: "Home folder", path: "~" }, { text: "storage", path: "/mnt/storage" }]);
  assert.deepEqual(S.places(undefined), [{ text: "Home folder", path: "~" }]);
});

test("folders: one level at a time, with what is left over", () => {
  const v = S.mapView(ok("map"));
  assert.equal(v.root, "/home/user");
  assert.equal(v.since, "14 December");
  const rows = S.folderRows(v, "/home/user");
  assert.deepEqual(rows.map((r) => [r.name, r.sizeText, r.change, r.opens]), [
    [".local", "82.4 GB", "+12.3 GB", true],
    ["Projects", "41.6 GB", "+19.2 GB", true],
    ["VMs", "32.0 GB", "", false],
    [".cache", "18.9 GB", "−800.0 MB", false],
    ["Videos", "6.1 GB", "", false],
    ["Downloads", "3.1 GB", "+2.7 GB", false],
    ["Files right in this folder", "300.0 MB", "", false],
  ]);
  assert.deepEqual(S.folderRows(v, "/home/user/Projects/uq").map((r) => r.name), ["target", "Smaller folders", "Files right in this folder"].sort((a, b) => (a === "target" ? -1 : b === "target" ? 1 : a < b ? -1 : 1)));
  assert.deepEqual(S.folderRows(v, "/nowhere"), []);
  assert.deepEqual(S.crumbsTo(v, "/home/user/Projects/uq", "Home folder"), [
    { name: "Home folder", path: "/home/user" }, { name: "Projects", path: "/home/user/Projects" }, { name: "uq", path: "/home/user/Projects/uq" },
  ]);
  assert.equal(S.mapView(failed).problem, "it broke");
});

test("what grew, and what to say before that is known", () => {
  const v = S.mapView(ok("map"));
  assert.deepEqual(v.grew.map((g) => [g.name, g.change]), [["~/Projects/uq/target", "+19.1 GB"], ["~/.local/share/Steam", "+12.1 GB"], ["~/Downloads", "+2.7 GB"]]);
  assert.match(v.note, /1 folder couldn't be read/);
  const first = ok("map");
  Object.assign(first.output.data, { since: null, grew: [], unread: 0 });
  assert.match(S.mapView(first).note, /^crumBS wrote down today's sizes\. From tomorrow/);
  const same = ok("map");
  Object.assign(same.output.data, { grew: [], unread: 0 });
  assert.equal(S.mapView(same).note, "No folder grew by 100 MB or more since 14 December.");
});

test("duplicates: what can be stored once, and what may go", () => {
  const v = S.dupesView(ok("dupes"));
  assert.equal(v.summary, "3 files are here more than once. The extra copies take 9.0 GB.");
  assert.equal(L.size(v.saves), "8.7 GB");
  assert.deepEqual(v.groups.map((g) => [g.name, g.detail, g.share !== ""]), [
    ["archlinux-2026.12.01-x86_64.iso", "2 copies of 5.9 GB", true],
    ["holiday.mkv", "3 copies of 1.4 GB", true],
    ["set.zip", "2 copies of 300.0 MB", false],
  ]);
  assert.deepEqual(v.groups[1].copies.map((c) => c.canTrash), [false, true, true]);
  // The copy that stays is never the one that goes.
  for (const g of v.groups) for (const c of g.copies) assert.notEqual(c.path, c.keep);
  assert.equal(S.dupesView(failed).problem, "it broke");
});

test("a copy that went, or a group stored once, leaves the list", () => {
  const v = S.dupesView(ok("dupes"));
  const two = S.withoutCopy(v, "/home/user/old laptop/holiday.mkv");
  assert.equal(two.groups[1].detail, "2 copies of 1.4 GB");
  assert.equal(two.saves, 7300000000, "one copy less to store");
  const one = S.withoutCopy(two, "/home/user/old laptop/holiday (1).mkv");
  assert.deepEqual(one.groups.map((g) => g.name), ["archlinux-2026.12.01-x86_64.iso", "set.zip"]);
  const none = S.withoutGroup(one, one.groups[0].key);
  assert.equal(none.shares, false);
  assert.equal(S.worked(ok("dupes-share")), true);
  assert.equal(L.outcome(ok("dupes-share")).message, "Freed 5.9 GB");
});

test("the automatic cleanup is on, off or unknown", () => {
  assert.deepEqual(S.upkeepView(ok("upkeep")), { on: false, last: "Last freed 2.3 GB on 20 December.", note: "", problem: "" });
  assert.match(S.upkeepView({ code: 0, output: { data: { enabled: true, tracks_use: false }, errors: [] } }).note, /^Only the trash/);
  assert.deepEqual(S.upkeepView(failed), { on: null, last: "", note: "", problem: "it broke" });
});

test("a container without a path is removed by its label, a preselected one with its kind", () => {
  const items = [
    { label: "docker build cache", path: null, size: 9, preselected: false },
    { label: "2 untagged docker images", path: null, size: 5, preselected: true },
    { label: "-rf", path: null, size: 1, preselected: false },
  ];
  assert.deepEqual(O.itemRows("containers", items).rows.map((r) => [r.command, r.target]), [["item-by-label", "docker build cache"], [null, "2 untagged docker images"], [null, "-rf"]]);
  assert.equal(O.itemRows("pkg-cache", items).rows[0].command, null);
});
