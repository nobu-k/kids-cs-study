// Tests how the steps of programs are recorded and drawn (web/src/steps).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { loadPyodide } from "pyodide";

import { bounds } from "../src/animation/scene.js";
import { installHarness, tracePython } from "../src/python_exec.js";
import { drawStep } from "../src/steps/drawing.js";

const pyodide = await loadPyodide();
installHarness(pyodide);
const { topics } = JSON.parse(readFileSync(process.env.LESSONS, "utf8"));
const sections = topics
  .flatMap((topic) => topic.sections.map((section) => ({ ...section, path: topic.id + "/" + section.id })))
  .filter((section) => "python" in section.code);

/** Records the steps of a section's program, with `code` instead of the answer. */
function traceSection(path, testName, code) {
  const section = sections.find((other) => other.path === path);
  let source = "";
  let [firstLine, lastLine] = [0, 0];
  for (const segment of section.code.python) {
    const text = segment.kind === "exercise" ? (code ?? section.answer.python ?? segment.code) : segment.code;
    const first = source.split("\n").length;
    source += text;
    if (segment.kind === "exercise") {
      [firstLine, lastLine] = [first, source.split("\n").length - 1];
    }
  }
  return tracePython(pyodide, { code: source, test: testName, firstLine, lastLine });
}

const testCode = (section) => section.code.python.find((segment) => segment.kind === "tests")?.code ?? "";

/** The names of the tests of a section. */
const testsOf = (section) => [...testCode(section).matchAll(/^def (test_\w+)/gm)].map((match) => match[1]);

const boxes = (frame) => frame.shapes.filter((shape) => shape.kind === "box").map((shape) => shape.text);

test("steps of push", () => {
  const { steps, end } = traceSection("vector/push", "test_push_adds_at_the_end");
  assert.equal(end, "passed");
  assert.deepEqual(steps.slice(0, 4).map((step) => step.event), ["line", "line", "line", "return"]);
  assert.deepEqual(steps[0].stack, ["push(7)"]);
  assert.equal(steps[0].caller[1], "v.push(7)");
  const frames = steps.map((step, index) => drawStep(step, steps[index - 1] ?? null));
  assert.deepEqual(boxes(frames[1]), ["", "", "", ""]);
  assert.deepEqual(boxes(frames[2]), ["7", "", "", ""]);
  const changed = frames[2].shapes.filter((shape) => shape.state === "focus");
  assert.deepEqual(changed.map((shape) => shape.text), ["7"]);
  // An arrow points to the next free slot.
  const arrow = frames[1].shapes.find((shape) => shape.text === "↑");
  assert.equal(arrow.note, "length");
  assert.equal(arrow.x, frames[1].shapes.find((shape) => shape.note === "0").x);
});

test("recursion with nested data", () => {
  const { steps } = traceSection("recursion/total_size", "test_many_levels");
  assert.equal(steps[0].caller[1], 'check_equal(f"total_size({item})", total_size(item), expected)');
  const deepest = steps.reduce((best, step) => (step.stack.length > best.stack.length ? step : best));
  // The generator expression is not a function that students have written.
  assert.deepEqual(deepest.stack, ["total_size([3, [10, [4]], 5])", "total_size([10, [4]])", "total_size([4])", "total_size(4)"]);
  const long = traceSection("recursion/total_size", "test_100_levels").steps[0].stack[0];
  assert.ok(long.length < 45, long);
});

test("chains, rings and trees", () => {
  const draw = (path, name) => {
    const { steps } = traceSection(path, name);
    return steps.map((step, index) => drawStep(step, steps[index - 1] ?? null));
  };
  const node = (frame, tag) => frame.shapes.find((shape) => shape.tag?.split(", ").includes(tag));

  const list = draw("linked_list/push_front", "test_push_front_several_times").at(-1);
  const nodes = list.shapes.filter((shape) => shape.id.startsWith("node"));
  assert.ok(nodes.length > 1 && nodes.every((shape) => shape.y === nodes[0].y));
  assert.equal(node(list, "self._head").x, Math.min(...nodes.map((shape) => shape.x)));
  assert.equal(list.links.length, nodes.length - 1);

  const ring = draw("lru_cache/put", "test_a_new_key_in_a_full_cache").at(-1);
  assert.equal(new Set(ring.shapes.filter((shape) => shape.id.startsWith("node")).map((shape) => shape.y)).size, 3);

  const tree = draw("balanced_tree/insert", "test_insert_in_ascending_order").at(-1);
  const root = node(tree, "self._root");
  assert.equal(root.text, "4");
  assert.equal(root.note, "height 3");
  const order = tree.shapes.filter((shape) => shape.id.startsWith("node")).sort((a, b) => a.x - b.x);
  assert.deepEqual(order.map((shape) => shape.text), ["1", "2", "3", "4", "5", "6", "7"]);
});

test("links that go in circles are drawn, too", () => {
  const code = "    def push_front(self, value):\n        self._head = Node(value, self._head)\n        self._head.next = self._head\n";
  const { steps } = traceSection("linked_list/push_front", "test_push_front_several_times", code);
  steps.forEach((step, index) => checkFrame(drawStep(step, steps[index - 1] ?? null), "step " + index));
});

test("the steps end with the error", () => {
  const { steps, end, message } = traceSection("vector/push", "test_push_one_element", "    def push(self, value):\n        self._buffer[9] = value\n");
  assert.equal(end, "failed");
  assert.match(message, /IndexError: there is no slot 9/);
  assert.equal(steps.at(-1).event, "raise");
  assert.match(steps.at(-1).message, /there is no slot 9/);
});

test("a wrong result is the message of the test", () => {
  const { end, message } = traceSection("vector/push", "test_push_one_element", "    def push(self, value):\n        pass\n");
  assert.equal(end, "failed");
  assert.match(message, /^len\(v\):\n {2}expected 1\n {2}got {6}0$/);
});

test("loops and recursions without an end are stopped", () => {
  const loop = "    def push(self, value):\n        while True:\n            value = 1\n";
  const { steps, end } = traceSection("vector/push", "test_push_one_element", loop);
  assert.equal(end, "stopped");
  assert.equal(steps.length, 1000);
  const recursion = traceSection("vector/push", "test_push_one_element", "    def push(self, value):\n        self.push(value)\n");
  assert.ok(recursion.steps.at(-1).stack.length <= 9);
  const outside = "    def push(self, value):\n        self._buffer = iter(int, 1)\n        sum(x for x in helper())\n\n\ndef helper():\n    while True:\n        yield 0\n";
  assert.equal(traceSection("vector/push", "test_push_one_element", outside).end, "stopped");
});

test("programs that are not valid are rejected", () => {
  assert.throws(() => traceSection("vector/push", "test_push_one_element", "    def push(self\n"), /SyntaxError/);
});

function checkFrame(frame, where) {
  const ids = frame.shapes.map((shape) => shape.id);
  const duplicate = ids.find((id, index) => ids.indexOf(id) !== index);
  assert.equal(duplicate, undefined, where + ": two shapes have the same id");
  for (const shape of frame.shapes) {
    assert.ok(Number.isFinite(shape.x) && Number.isFinite(shape.y), where + ": " + shape.id + " has no place");
    assert.ok(!/undefined|NaN/.test(shape.text + (shape.note ?? "") + (shape.tag ?? "")), where + ": " + shape.id);
  }
  for (const link of frame.links) {
    assert.ok(ids.includes(link.from) && ids.includes(link.to), where + ": link " + link.id);
  }
}

test("all answers of the course can be recorded and drawn", () => {
  let [count, pictures] = [0, 0];
  for (const section of sections) {
    const names = testsOf(section).slice(0, 3);
    for (const name of names.length > 0 ? names : [null]) {
      const where = section.path + " " + name;
      const trace = traceSection(section.path, name);
      assert.notEqual(trace.end, "failed", where + ": " + trace.message);
      assert.ok(trace.steps.length > 0, where + " has no steps");
      const frames = trace.steps.map((step, index) => drawStep(step, trace.steps[index - 1] ?? null));
      frames.forEach((frame, index) => checkFrame(frame, where + ", step " + index));
      count += 1;
      pictures += frames.some((frame) => frame.shapes.length > 0) ? 1 : 0;
      if (frames.some((frame) => frame.shapes.length > 0)) {
        // Complete programs, and tests that read a text of the student, work with more data.
        const isLarge = name === null || testCode(section).includes("stdin");
        assert.ok(bounds(frames).width <= (isLarge ? 2000 : 1100), where + " is too wide");
      }
    }
  }
  // The others only use numbers and texts, which are not drawn but listed.
  assert.ok(pictures > 0.8 * count, pictures + " of " + count + " have a picture");
});
