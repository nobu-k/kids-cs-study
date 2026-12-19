// Tests the indentation rules of web/src/editor.ts.
import assert from "node:assert/strict";
import { test } from "node:test";

import { changeLines, indent, nextIndent, spacesToDelete, toggleComments, unindent } from "../src/editor.js";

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

/** Applies a change of the lines that contain the selection, which is marked with | in the text. */
function change(text, action) {
  const start = text.indexOf("|");
  const end = Math.max(start, text.lastIndexOf("|") - 1);
  const value = text.replaceAll("|", "");
  const result = changeLines(value, start, end, action);
  const [from, to] = result.selection;
  const changed = value.slice(0, result.start) + result.text + value.slice(result.end);
  return changed.slice(0, from) + "|" + changed.slice(from, to) + (from === to ? "" : "|") + changed.slice(to);
}

test("selected lines are indented together", () => {
  assert.equal(change("a\nb|\n\nc|\nd", indent), "a\n|    b\n\n    c|\nd");
  assert.equal(change("|a\nb\n|c", indent), "|    a\n    b|\nc");
});

test("selected lines lose one level of indentation", () => {
  assert.equal(change("    a|b", unindent), "a|b");
  assert.equal(change(" |   a", unindent), "|a");
  assert.equal(change("|      a\n  b|", unindent), "|  a\nb|");
});

test("lines become comments and code again", () => {
  const comment = (lines) => toggleComments(lines, "#");
  assert.equal(change("|    a\n\n        b|\nc", comment), "|    # a\n\n    #     b|\nc");
  assert.equal(change("|    # a\n\n    #     b|\nc", comment), "|    a\n\n        b|\nc");
  assert.equal(change("# a\nb|", comment), "# a\n# b|");
  assert.deepEqual(toggleComments(["# a", "b"], "#"), ["# # a", "# b"]);
});
