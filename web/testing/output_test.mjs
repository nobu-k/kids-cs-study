// Tests how values are read and how the output of programs is shown.
import assert from "node:assert/strict";
import { test } from "node:test";

import { JSDOM } from "jsdom";

import { comparison } from "../src/comparison.js";
import { OutputView } from "../src/output.js";
import { parseList, parseTable, parseTree } from "../src/values.js";

const { window } = new JSDOM("<div id=output></div>", { pretendToBeVisual: true });
window.matchMedia = () => ({ matches: true });
globalThis.window = window;
globalThis.document = window.document;

test("lists are split at their own commas", () => {
  assert.deepEqual(parseList("[]"), []);
  assert.deepEqual(parseList("[7, None, (1, 2), [3, 4]]"), ["7", "None", "(1, 2)", "[3, 4]"]);
  assert.deepEqual(parseList("['a, b', \"]\", 'it\\'s']"), ["'a, b'", '"]"', "'it\\'s'"]);
  assert.deepEqual(parseList("[Some(7), None]"), ["Some(7)", "None"]);
  for (const text of ["7", "None", "[1, 2", "[1)]", "[1] + [2]", "['a]"]) {
    assert.equal(parseList(text), null, text);
  }
});

test("tables have rows of the same length", () => {
  assert.deepEqual(parseTable("[[1, 2], [3, 4]]"), [["1", "2"], ["3", "4"]]);
  assert.equal(parseTable("[[1, 2], [3]]"), null);
  assert.equal(parseTable("[1, 2]"), null);
  assert.equal(parseTable("[[1], [2]]"), null);
});

test("trees", () => {
  const leaf = (text) => ({ text, left: null, right: null });
  assert.deepEqual(parseTree("'5(2, 8(-, 9))'"), {
    text: "5",
    left: leaf("2"),
    right: { text: "8", left: null, right: leaf("9") },
  });
  assert.equal(parseTree('"-"'), null);
  for (const text of ["5", "'5(2'", "'5(2)'", "'f(a b, c)'", "'(1 + 2)'", "'5(1, 2, 3)'"]) {
    assert.equal(parseTree(text), undefined, text);
  }
});

const texts = (root, selector) => [...root.querySelectorAll(selector)].map((element) => element.textContent);

test("different elements of lists are marked", () => {
  const element = comparison("[7, 2, 9]", "[7, 3]");
  assert.deepEqual(texts(element, "td.wrong"), ["3"]);
  assert.equal(element.querySelectorAll("td.missing").length, 1);
  assert.deepEqual(texts(comparison("[7]", "[7, 2]"), "td.wrong"), ["2"]);
});

test("long lists are shown around the first difference", () => {
  const numbers = Array.from({ length: 1000 }, (_, index) => index);
  const wrong = numbers.with(500, -1);
  const element = comparison(JSON.stringify(numbers), JSON.stringify(wrong));
  assert.deepEqual(texts(element, "td.wrong"), ["-1"]);
  assert.ok(texts(element, "th").includes("500"));
  assert.ok(element.querySelectorAll("td").length < 50);
  assert.ok(element.querySelector("details") !== null);
});

test("trees become pictures", () => {
  const element = comparison("'5(2, 8)'", "'5(8, 2)'");
  assert.equal(element.querySelectorAll("svg").length, 2);
  assert.equal(element.querySelectorAll(".shape.wrong").length, 2);
  assert.match(comparison("'5(2, 8)'", "'-'").textContent, /empty tree/);
});

test("other values are compared as texts", () => {
  assert.deepEqual(texts(comparison("'abcdef'", "'abxdef'"), "mark"), ["c", "x"]);
  assert.deepEqual(texts(comparison("7", "None"), "mark"), ["7", "None"]);
  const long = "x".repeat(5000);
  assert.ok(comparison("'" + long + "a'", "'" + long + "b'").querySelector(".texts").textContent.length < 200);
});

function show(...writes) {
  const root = window.document.getElementById("output");
  const lines = [];
  const view = new OutputView(root, { onLine: (line) => lines.push(line), onSteps() {} });
  view.clear();
  for (const [stream, text] of writes) {
    view.write(stream, text);
  }
  return { root, view, lines };
}

const REPORT =
  "ok    first\nFAIL  second\n      the elements:\n        expected [1]\n        got      [2]\n        line 12\n" +
  "\n1 of 2 tests passed.\n";

test("a report looks the same however it is split", () => {
  const whole = show(["stdout", "mine\n" + REPORT]).root.innerHTML;
  assert.match(whole, /mine/);
  for (let size = 1; size < 30; size += 1) {
    const parts = ("mine\n" + REPORT).match(new RegExp("[^]{1," + size + "}", "g"));
    const { root, view } = show(...parts.map((part) => ["stdout", part]));
    assert.equal(root.textContent, "mine\n✓first✗secondthe elements:0expected1got2line 121 of 2 tests passed.");
    assert.deepEqual(view.testCounts, { passed: 1, all: 2 });
    assert.deepEqual(view.errorLines, [12]);
  }
});

test("output without a line break is visible at once", () => {
  const { root, view } = show(["stdout", "Name: "]);
  assert.equal(root.textContent, "Name: ");
  view.write("stderr", "oops\n");
  view.write("stdout", "x");
  assert.equal(root.textContent, "Name: oops\nx");
});

test("what the user waits for disappears when there is output, or at the end", () => {
  const { root, view } = show();
  view.wait("Loading...");
  assert.equal(root.textContent, "Loading...");
  view.write("stdout", "done\n");
  assert.equal(root.textContent, "done\n");
  view.clear();
  view.wait("Loading...");
  view.finish();
  assert.equal(root.textContent, "");
});

test("compiler messages lead to the program, and warnings are not errors", () => {
  const { root, view, lines } = show([
    "stderr",
    "warning: unused\n --> main.rs:3:5\nerror[E0308]: mismatched types\n --> main.rs:12:9\nhelp: try\n --> main.rs:15:1\n",
  ]);
  assert.deepEqual(view.errorLines, [12]);
  root.querySelectorAll("button")[1].click();
  assert.deepEqual(lines, [12]);
});

test("only the first failed test is unfolded", () => {
  const { root } = show(["stdout", "FAIL  a\n      x\nok    b\nFAIL  c\n      y\n"]);
  assert.deepEqual([...root.querySelectorAll("details")].map((test) => test.open), [true, false]);
});

test("common errors are explained, but not again and again", () => {
  const { root } = show(
    ["stdout", "FAIL  a\n      RecursionError: maximum recursion depth exceeded\n"],
    ["stderr", "error[E0382]: use of moved value: `x`\n --> main.rs:4:5\nerror[E0382]: use of moved value: `y`\n"],
  );
  assert.match(root.querySelector(".test .explanation").textContent, /called itself/);
  assert.equal(root.querySelectorAll(".explanation").length, 2);
  assert.ok(texts(root, ".explanation code").includes("take()"));
});

test("very long output is cut", () => {
  const { root } = show(["stdout", "x\n".repeat(200_000)]);
  assert.ok(root.textContent.length < 201_000);
  assert.match(root.textContent, /output truncated/);
});
