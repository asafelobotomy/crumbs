// Node tests for the drives, big files and advice of the Storage and cleanup page (space.js), and
// for the kinds that run only when switched on (prefs.js).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { loadLogic } from "./load-logic.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const pageDir = join(here, "..", "..", "uq", "pages", "crumbs");
const S = loadLogic(join(pageDir, "space.js"));
const P = loadLogic(join(pageDir, "prefs.js"));
const ok = (name) => ({ code: 0, output: JSON.parse(readFileSync(join(here, "fixtures", `${name}.json`), "utf8")) });
const failed = { code: 1, output: { schema_version: 1, command: "x", data: null, errors: [{ source: "cli", message: "it broke" }] } };

test("drives: names, use and what is low; the boot partition is left out", () => {
  const v = S.drivesView(ok("drives"));
  assert.deepEqual(v.rows.map((r) => [r.name, r.text, r.freeText, r.low]), [
    ["This computer", "220.0 GB of 238.0 GB used", "18.0 GB free", true],
    ["storage", "231.0 GB of 932.0 GB used", "701.0 GB free", false],
  ]);
  assert.ok(v.rows[0].part > 0.92 && v.rows[0].part < 0.93);
  assert.equal(S.drivesView(failed).problem, "it broke");
});

test("big files: only what crumBS may move has a path to move, and the rest says why", () => {
  const v = S.bigView(ok("big"));
  assert.equal(v.rows.length, 4);
  assert.equal(v.rows[0].name, "windows 11.qcow2");
  assert.equal(v.rows[0].sizeText, "50.0 GB", "a file is as big as it is, snapshots or not");
  assert.equal(v.rows[0].detail, "~/VMs · Virtual machine disk · not opened for 3 days");
  assert.equal(v.rows[0].path, "/home/user/VMs/windows 11.qcow2");
  assert.equal(v.rows[2].path, null);
  assert.match(v.rows[2].detail, /not opened for 2 years · in a folder crumBS never cleans$/);
  assert.equal(v.rows[3].path, null);
  assert.match(v.rows[3].detail, /opened today/);
  assert.match(v.summary, /^4 files of 100\.0 MB or more, 122\.4 GB together$/);
  assert.equal(S.bigView({ code: 0, output: { schema_version: 1, command: "big", data: { files: [], found: 0, total: 0, min: 1 }, errors: [] } }).summary, "No big files found.");
});

test("a folder's address is safe for any name", () => {
  assert.equal(S.folderOf("/a/b/c.iso"), "/a/b");
  assert.equal(S.folderOf("/c.iso"), "/");
  assert.equal(S.folderUrl("/a b/50% #1?"), "file:///a%20b/50%25%20%231%3F");
});

test("a file name with a line break can't be moved from the page", () => {
  const o = ok("big");
  o.output.data.files[0].path = "/home/user/a\nb.iso";
  assert.equal(S.bigView(o).rows[0].path, null);
});

test("advice: what it is, where, and the command to run by hand", () => {
  const v = S.adviceView(ok("advice"));
  assert.equal(v.rows[0].folder, "/home/user/Projects/romforge");
  assert.equal(v.rows[0].command, "git -C ~/Projects/romforge gc");
  assert.equal(v.rows[1].folder, "");
  assert.equal(v.rows[1].sizeText, "8.0 GB");
  assert.equal(S.adviceView(failed).problem, "it broke");
});

test("the low-space warning is on, off or unknown", () => {
  const says = (data) => S.watchOn({ code: 0, output: { schema_version: 1, command: "watch", data, errors: [] } });
  assert.equal(says({ enabled: true }), true);
  assert.equal(says({ enabled: false }), false);
  assert.equal(S.watchOn(failed), null);
});

test("old AI chats are off until categories_on names them, like build folders", () => {
  for (const kind of ["build-output", "agent-history"]) {
    assert.equal(P.categoryOn(kind, { on: [], off: [] }), false);
    assert.equal(P.categoryOn(kind, { on: [kind], off: [] }), true);
  }
  assert.equal(P.categoryOn("cache", { on: [], off: [] }), true);
});
