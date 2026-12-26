// The window's reader of page.toml agrees with the kit's (tests/uq/toml-lite.mjs), and the
// table it makes has what Commands.qml needs for every command.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { parseToml as kit } from "../../tests/uq/toml-lite.mjs";
import { parseToml as ours } from "../qml/toml.mjs";

const text = readFileSync(new URL("../../uq/pages/crumbs/page.toml", import.meta.url), "utf8");

test("both readers give the same page.toml", () => {
  assert.deepEqual(ours(text), kit(text));
});

test("every command has an id, a crumbs argv and patterns that are anchored", () => {
  const doc = ours(text);
  assert.ok(doc.command.length >= 40);
  for (const c of doc.command) {
    assert.equal(typeof c.id, "string");
    assert.equal(c.argv[0], "/usr/bin/crumbs");
    assert.ok(c.argv.length >= 2);
    for (const a of c.args || []) {
      assert.ok(a.pattern.startsWith("^") && a.pattern.endsWith("$"), `${c.id}: ${a.pattern}`);
      new RegExp(a.pattern);
    }
  }
});

test("no command the window can run forces anything", () => {
  for (const c of ours(text).command)
    for (const word of ["--force", "--desktop", "--permanent", "-i"])
      assert.ok(!c.argv.includes(word), `${c.id} has ${word}`);
});
