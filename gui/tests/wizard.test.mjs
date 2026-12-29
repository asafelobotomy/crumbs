// The guided cleanup's logic (gui/qml/wizard.js) on the Settings page's fixtures, and its own
// commands (gui/wizard.toml) against page.toml's.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { loadLogic } from "../../tests/uq/load-logic.mjs";
import { parseToml } from "../qml/toml.mjs";

const page = (f) => new URL(`../../uq/pages/crumbs/${f}`, import.meta.url);
const Wizard = loadLogic(new URL("../qml/wizard.js", import.meta.url));
const Logic = loadLogic(page("logic.js"));
const Overview = loadLogic(page("overview.js"));
const Space = loadLogic(page("space.js"));
const Storage = loadLogic(page("storage.js"));
const Apps = loadLogic(page("apps.js"));
const fx = (name) => ({ code: 0, output: JSON.parse(readFileSync(new URL(`../../tests/uq/fixtures/${name}.json`, import.meta.url), "utf8")) });

const lists = () => {
  const big = fx("big");
  return {
    files: Wizard.kindRows(Overview.spaceView(fx("scan")).rows, false),
    system: Wizard.kindRows(Overview.spaceView(fx("scan-system")).rows, true),
    big: Wizard.bigRows(Space.bigView(big).rows, big.output.data.files),
    dupes: Wizard.dupeRows(Storage.dupesView(fx("dupes")).groups),
    leftovers: Wizard.leftoverRows(Apps.orphansList(fx("orphans").output.data)),
  };
};
const markAll = (l) => Object.fromEntries(Object.values(l).flat().filter((r) => r.can).map((r) => [r.key, true]));

test("every step has rows from the fixtures, and only your own files start marked", () => {
  const l = lists();
  for (const k of ["files", "system", "big", "dupes", "leftovers"]) assert.ok(l[k].length > 0, `${k} has no rows`);
  assert.ok(l.files.some((r) => r.marked));
  for (const k of ["system", "big", "dupes", "leftovers"]) assert.ok(l[k].every((r) => !r.marked), `${k} starts marked`);
  const first = Wizard.firstMarks(l.files);
  assert.deepEqual(Object.keys(first).sort(), l.files.filter((r) => r.marked && r.can).map((r) => r.key).sort());
});

test("nothing marked is no plan; a row that can't be cleaned never gets into one", () => {
  const l = lists();
  assert.deepEqual(Wizard.plan(l, {}), []);
  const every = Object.fromEntries(Object.values(l).flat().map((r) => [r.key, true]));
  const blocked = Object.values(l).flat().filter((r) => !r.can);
  const args = Wizard.plan(l, every).flatMap((s) => s.args);
  for (const r of blocked) if (r.path) assert.ok(!args.includes(r.path), `${r.path} is in the plan`);
});

test("the plan: kinds in one run each way, the system's last of them, one run per file", () => {
  const l = lists();
  const plan = Wizard.plan(l, markAll(l));
  const ids = plan.map((s) => s.command);
  for (const id of ["wizard-clean-for-good", "wizard-clean", "wizard-clean-system"]) assert.ok(ids.filter((x) => x === id).length <= 1, `${id} runs twice`);
  assert.ok(ids.includes("wizard-clean-system"));
  assert.ok(ids.includes("big-trash") && ids.includes("dupes-trash") && ids.includes("orphan-trash"));
  for (const s of plan) {
    assert.equal(s.password, s.command === "wizard-clean-system");
    assert.equal(s.forGood, s.command === "wizard-clean-for-good" || s.command === "wizard-clean-system");
    if (s.command === "dupes-trash") assert.notEqual(s.args[0], s.args[1], "a copy kept is the copy trashed");
  }
  // every kind goes to the run that does to it what the page's own button does
  for (const s of plan.filter((x) => x.command.startsWith("wizard-")))
    for (const c of s.args) assert.equal("wizard-" + Logic.cleanCommandFor(c), s.command);
});

test("a duplicated file keeps its first copy and trashes each other one once", () => {
  const l = lists();
  const row = l.dupes.find((r) => r.can);
  const plan = Wizard.plan(l, { [row.key]: true });
  assert.equal(plan.length, row.pairs.length);
  assert.ok(plan.every((s) => s.args[1] === row.pairs[0][1]));
  assert.equal(new Set(plan.map((s) => s.args[0])).size, plan.length);
});

test("the question says how much, and what can't be put back", () => {
  const l = lists();
  const all = Wizard.question(Wizard.plan(l, markAll(l)), Logic.size);
  assert.match(all, /^Clean up \d+ things, about [\d.]+ [kMGT]?B\?/);
  assert.match(all, /deleted for good/);
  assert.match(all, /needs your password and can't be undone/);
  assert.match(all, /The rest goes to the trash/);
  const one = l.big.find((r) => r.can);
  assert.match(Wizard.question(Wizard.plan(l, { [one.key]: true }), Logic.size), /^Clean up 1 thing, about .*\? Everything goes to the trash, and crumBS can put it back\.$/);
  // the window's confirm dialog draws its button red on these words
  assert.match(all, /for good|can't be undone/);
});

test("the tally counts what is marked and can be cleaned", () => {
  const l = lists();
  assert.deepEqual(Wizard.tally(l, {}), { count: 0, bytes: 0 });
  const t = Wizard.tally(l, markAll(l));
  assert.equal(t.count, Object.values(l).flat().filter((r) => r.can).length);
  assert.ok(t.bytes > 0);
});

test("wizard.toml: page.toml's clean commands, for several kinds, and nothing else", () => {
  const own = parseToml(readFileSync(new URL("../wizard.toml", import.meta.url), "utf8")).command;
  const theirs = Object.fromEntries(parseToml(readFileSync(page("page.toml"), "utf8")).command.map((c) => [c.id, c]));
  assert.deepEqual(own.map((c) => c.id), ["wizard-clean", "wizard-clean-for-good", "wizard-clean-system"]);
  for (const c of own) {
    const base = theirs[c.id.replace("wizard-", "")];
    assert.deepEqual(c.argv, base.argv);
    assert.deepEqual(c.args, base.args);
    assert.equal(c.confirm, base.confirm);
    assert.equal(c.repeat, c.args[0].pattern.split("|").length, `${c.id}: repeat is the number of kinds`);
    assert.ok(!c.argv.some((a) => ["--force", "--permanent", "--desktop", "-i", "--close-running"].includes(a)));
  }
});
