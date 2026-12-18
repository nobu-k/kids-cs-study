// Tests the indentation rules of web/src/editor.ts.
import assert from "node:assert/strict";
import { test } from "node:test";

import { nextIndent, spacesToDelete } from "../src/editor.js";

test("a new line keeps the indentation", () => {
  assert.equal(nextIndent(""), "");
  assert.equal(nextIndent("x = 1"), "");
  assert.equal(nextIndent("        x = 1"), "        ");
});

test("a new line is indented one level more after an opening token", () => {
  assert.equal(nextIndent("    if x:"), "        ");
  assert.equal(nextIndent("    if x { "), "        ");
  assert.equal(nextIndent("call("), "    ");
});

test("backspace removes one level of indentation", () => {
  assert.equal(spacesToDelete("        "), 4);
  assert.equal(spacesToDelete("      "), 2);
  assert.equal(spacesToDelete("    "), 4);
});

test("backspace removes one character after other text", () => {
  assert.equal(spacesToDelete(""), 1);
  assert.equal(spacesToDelete("    x"), 1);
  assert.equal(spacesToDelete("x    "), 1);
});
