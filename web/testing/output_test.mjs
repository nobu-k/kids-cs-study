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

test("a test shows the times for growing inputs", () => {
  const { root, view } = show(["stdout", "ok    small\n@try\tfields\t2000\n@time\t12.3\n@try\tfields\t4000\n@time\t48\nok    large\n"]);
  assert.deepEqual(texts(root, ".attempts td"), ["2,000", "12 ms", "4,000", "48 ms"]);
  assert.equal(root.querySelector(".attempts-message").hidden, true);
  view.write("stdout", "@try\tcoins\t5\n@time\t1\nok    other\n");
  assert.equal(root.querySelectorAll(".attempts").length, 2);
  view.finish();
  assert.equal(root.querySelector(".stopped"), null);
});

test("an error ends an attempt", (context) => {
  context.mock.timers.enable({ apis: ["setInterval"] });
  const { root } = show(["stdout", "@try\tcoins\t10\n@time\t100\n@try\tcoins\t12\n@time\t400\n@try\tcoins\t60\nFAIL  many coins\n      KeyError: 3\n"]);
  context.mock.method(performance, "now", () => 1e9);
  context.mock.timers.tick(5000);
  assert.equal(texts(root, ".attempts td").at(-1), "failed");
  assert.equal(root.querySelector(".attempts-message").hidden, true);
});

test("a program that never finishes counts the seconds and says how long it takes", async (context) => {
  context.mock.timers.enable({ apis: ["setInterval"] });
  let now = 0;
  context.mock.method(performance, "now", () => now);
  const lines = [16, 18, 20, 22].map((size) => "@try\tfields\t" + size + "\n@time\t" + 2 ** size / 20_000 + "\n");
  const { root, view } = show(["stdout", lines.join("") + "@try\tfields\t64\n"]);
  const last = () => texts(root, ".attempts td").at(-1);
  const message = root.querySelector(".attempts-message");
  assert.equal(last(), "…");
  now = 4300;
  context.mock.timers.tick(200);
  assert.equal(last(), "running for 4 s");
  assert.equal(message.textContent, "At this pace, it takes about 29,000 years. Press Stop when you have seen enough.");
  view.finish();
  assert.equal(last(), "stopped after 4.3 s");
  assert.match(message.textContent, /would take about 29,000 years\. .* another idea/);
  now = 9000;
  context.mock.timers.tick(5000);
  assert.equal(last(), "stopped after 4.3 s");
});

test("pictures are an animation", () => {
  const { root } = show(["stdout", "@picture\tone\t#.r/##9\n@picture\ttwo\t.../.b.\nok    draw\n"]);
  assert.equal(root.querySelectorAll(".pictures").length, 1);
  const svg = root.querySelector(".pictures svg");
  assert.equal(svg.getAttribute("viewBox"), "0 0 3 2");
  const paths = () => [...svg.querySelectorAll("path")].map((path) => path.getAttribute("class") + " " + path.getAttribute("d"));
  assert.deepEqual(paths(), ["cell-ink M0 0h1v1h-1zM0 1h2v1h-2z", "cell-r M2 0h1v1h-1z", "cell-9 M2 1h1v1h-1z"]);
  assert.equal(root.querySelector(".pictures .animation-caption").textContent, "one");
  const forward = [...root.querySelectorAll(".pictures button")].find((button) => button.textContent === "Step ▶");
  forward.click();
  assert.deepEqual(paths(), ["cell-b M1 1h1v1h-1z"]);
  assert.equal(root.querySelector(".pictures .animation-caption").textContent, "two");
  assert.deepEqual(texts(root, ".test-name"), ["draw"]);
});

test("a single picture needs no controls", () => {
  const { root } = show(["stdout", "@picture\tone\t#\nok    draw\n"]);
  assert.equal(root.querySelector(".pictures .step-controls").hidden, true);
});

test("tables are shown next to each other, with marked rows", () => {
  const table = (caption, value) => "@table\t" + caption + "\t" + JSON.stringify(value) + "\n";
  const { root } = show([
    "stdout",
    table("Your result", { columns: ["name", "born"], rows: [["Ana", "7"], ["Ben", "NULL"]], marks: ["", "wrong"], all: 5 }) +
      table("Expected", { columns: ["name", "born"], rows: [], marks: [] }) +
      "FAIL  first\n      1 row should not be there.\n" +
      table("Result", { columns: ["x"], rows: [["1"]] }) +
      "ok    second\n",
  ]);
  const groups = [...root.querySelectorAll(".result-tables")];
  assert.deepEqual(groups.map((group) => group.children.length), [2, 1]);
  assert.deepEqual(texts(groups[0], "tr.wrong td"), ["Ben", "NULL"]);
  assert.deepEqual(texts(groups[0], ".note"), ["and 3 more", "no rows"]);
  assert.deepEqual(texts(groups[0], ".number"), ["7"]);
});
