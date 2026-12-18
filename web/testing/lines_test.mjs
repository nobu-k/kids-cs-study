// Tests web/src/lines.ts.
import assert from "node:assert/strict";
import { test } from "node:test";

import { completeLines, lineCount, lineNumbers } from "../src/lines.js";

test("completes the last line", () => {
  assert.equal(completeLines("a\nb"), "a\nb\n");
  assert.equal(completeLines("a\nb\n"), "a\nb\n");
  assert.equal(completeLines(""), "\n");
});

test("counts complete lines", () => {
  assert.equal(lineCount(""), 0);
  assert.equal(lineCount("\n"), 1);
  assert.equal(lineCount("a\n\nb\n"), 3);
});

test("numbers lines", () => {
  assert.equal(lineNumbers(9, 3), "9\n10\n11");
  assert.equal(lineNumbers(1, 0), "");
});
