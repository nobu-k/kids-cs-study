// Tests when the questions about a section come back.
import assert from "node:assert/strict";
import { beforeEach, test } from "node:test";

const items = new Map();
globalThis.localStorage = {
  getItem: (key) => items.get(key) ?? null,
  setItem: (key, value) => void items.set(key, value),
  removeItem: (key) => void items.delete(key),
};
const { review } = await import("../src/review.js");

beforeEach(() => items.clear());

test("questions come on the next day for the first time", () => {
  review.plan("vector/push", new Date(2026, 0, 31, 23, 50));
  assert.equal(review.isDue("vector/push", new Date(2026, 0, 31, 23, 59)), false);
  assert.equal(review.isDue("vector/push", new Date(2026, 1, 1, 0, 10)), true);
  // Solving the section again changes nothing.
  review.plan("vector/push", new Date(2026, 1, 1, 9));
  assert.equal(review.isDue("vector/push", new Date(2026, 1, 1, 9)), true);
});

test("the pauses get longer, until the questions are not asked anymore", () => {
  let now = new Date(2026, 2, 1, 12);
  review.plan("vector/push", now);
  const pauses = [];
  for (;;) {
    const days = review.daysLeft(["vector/push"], now);
    if (days === null) {
      break;
    }
    pauses.push(days);
    now = new Date(now);
    now.setDate(now.getDate() + days);
    assert.equal(review.isDue("vector/push", now), true);
    review.record("vector/push", true, now);
    assert.equal(review.isDue("vector/push", now), false);
  }
  assert.deepEqual(pauses, [1, 4, 14, 45]);
  assert.equal(review.isDue("vector/push", new Date(2036, 0, 1)), false);
});

test("a wrong answer begins again", () => {
  const now = new Date(2026, 2, 1, 12);
  review.plan("vector/push", now);
  review.record("vector/push", true, now);
  review.record("vector/push", true, now);
  assert.equal(review.daysLeft(["vector/push"], now), 14);
  review.record("vector/push", false, now);
  assert.equal(review.daysLeft(["vector/push"], now), 1);
  review.plan("vector/pop", new Date(2026, 1, 1));
  assert.equal(review.daysLeft(["vector/push", "vector/pop"], now), 0);
});

test("sections that were solved before there were questions are due", () => {
  const now = new Date(2026, 2, 1);
  assert.equal(review.isDue("vector/push", now), true);
  assert.equal(review.daysLeft(["vector/push"], now), 0);
  assert.equal(review.daysLeft([], now), null);
  items.set("cs-study.review.vector/push", "nonsense");
  assert.equal(review.isDue("vector/push", now), true);
});
