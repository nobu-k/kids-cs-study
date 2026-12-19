// Tests the animations in web/src/animation.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { ANIMATIONS } from "../src/animation/catalog.js";
import { bounds, parseNumbers, randomNumbers } from "../src/animation/scene.js";

const lessons = JSON.parse(readFileSync(process.env.LESSONS, "utf8"));
const sections = lessons.topics.flatMap((topic) =>
  topic.sections.map((section) => ({ ...section, path: topic.id + "/" + section.id })),
);

/** The numbers that students could use for an animation. */
function inputs(animation) {
  const input = animation.numbers;
  if (input === undefined) {
    return [[]];
  }
  const [min, max] = input.count;
  return [
    input.initial,
    input.initial.slice(0, min),
    Array.from({ length: max }, (_, index) => index + 1),
    Array.from({ length: max }, (_, index) => max - index),
    Array.from({ length: max }, () => 5),
    Array.from({ length: max }, (_, index) => -(index % 3)),
    ...Array.from({ length: 20 }, () => randomNumbers(input)),
  ];
}

function checkFrame(frame, where) {
  assert.ok(frame.caption.trim() !== "", where + ": a step needs a caption");
  assert.ok(!/undefined|NaN|null/.test(frame.caption), where + ": " + frame.caption);
  const ids = frame.shapes.map((shape) => shape.id);
  const duplicate = ids.find((id, index) => ids.indexOf(id) !== index);
  assert.equal(duplicate, undefined, where + ": two shapes have the same id");
  for (const shape of frame.shapes) {
    assert.ok(Number.isFinite(shape.x) && Number.isFinite(shape.y), where + ": " + shape.id + " has no place");
    assert.ok(!/undefined|NaN|null/.test(shape.text + (shape.note ?? "")), where + ": " + shape.id + " = " + shape.text);
  }
  const linkIds = frame.links.map((link) => link.id);
  assert.equal(new Set(linkIds).size, linkIds.length, where + ": two links have the same id");
  for (const link of frame.links) {
    assert.ok(ids.includes(link.from), where + ": link " + link.id + " starts nowhere");
    assert.ok(ids.includes(link.to), where + ": link " + link.id + " ends nowhere");
  }
}

for (const [id, animation] of Object.entries(ANIMATIONS)) {
  test("animation " + id, () => {
    assert.ok(animation.title !== "");
    for (const numbers of inputs(animation)) {
      const frames = animation.frames([...numbers]);
      assert.ok(frames.length >= 2, id + " needs more than one step");
      frames.forEach((frame, index) => checkFrame(frame, id + " with [" + numbers + "], step " + (index + 1)));
      const box = bounds(frames);
      assert.ok(box.width <= 900 && box.height <= 620, id + " with [" + numbers + "] is too large: " + JSON.stringify(box));
    }
  });
}

test("each section refers to an existing animation", () => {
  for (const section of sections) {
    if (section.animation !== null) {
      assert.ok(section.animation in ANIMATIONS, section.path + ": unknown animation " + section.animation);
    }
  }
});

test("each animation is used", () => {
  const used = new Set(sections.map((section) => section.animation));
  assert.deepEqual(Object.keys(ANIMATIONS).filter((id) => !used.has(id)), []);
});

/** The elements of an array in the last step, from the left to the right. */
function finalArray(id, numbers) {
  const frames = ANIMATIONS[id].frames(numbers);
  const boxes = frames[frames.length - 1].shapes.filter((shape) => shape.kind === "box" && shape.y === 0);
  return boxes.sort((a, b) => a.x - b.x).map((shape) => Number(shape.text));
}

test("the arrays end in the right state", () => {
  assert.deepEqual(finalArray("vector-push", [7, 2, 9, 5, 4]), [7, 2, 9, 5, 4]);
  assert.deepEqual(finalArray("vector-insert", [8, 7, 2, 9]), [7, 8, 2, 9]);
  assert.deepEqual(finalArray("vector-remove", [7, 2, 9, 5]), [7, 9, 5]);
  assert.deepEqual(finalArray("vector-swap-remove", [7, 2, 9, 5]), [7, 5, 9]);
  assert.deepEqual(finalArray("vector-reverse", [7, 2, 9, 5]), [5, 9, 2, 7]);
  assert.deepEqual(finalArray("vector-retain", [7, 2, 9, 4]), [2, 4]);
  assert.deepEqual(finalArray("vector-dedup", [7, 7, 2, 2, 7]), [7, 2, 7]);
  for (const id of ["insertion-sort", "quicksort"]) {
    for (let round = 0; round < 50; round += 1) {
      const numbers = Array.from({ length: 1 + (round % 8) }, () => Math.floor(Math.random() * 10));
      assert.deepEqual(finalArray(id, numbers), [...numbers].sort((a, b) => a - b), id);
    }
  }
});

test("numbers are checked", () => {
  const input = { label: "", initial: [1, 2], count: [1, 3] };
  assert.deepEqual(parseNumbers(" 3, 4  -5", input), [3, 4, -5]);
  assert.equal(typeof parseNumbers("3 x", input), "string");
  assert.equal(typeof parseNumbers("3.5", input), "string");
  assert.equal(typeof parseNumbers("", input), "string");
  assert.equal(typeof parseNumbers("1 2 3 4", input), "string");
  assert.equal(randomNumbers(input).length, 2);
});
