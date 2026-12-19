// Tests how long programs are expected to run (web/src/forecast.ts).
import assert from "node:assert/strict";
import { test } from "node:test";

import { largerSizes } from "../src/chart.js";
import { describeTime, forecast, isLongerThanTheUniverse } from "../src/forecast.js";

const YEAR = 365.25 * 24 * 60 * 60 * 1000;

/** Measurements that are up to 10 % wrong, as in real life. */
function measured(sizes, time) {
  return sizes.map((size, index) => ({ size, milliseconds: time(size) * [1.1, 0.95, 1.05, 0.97, 1.02][index % 5] }));
}

function assertAbout(actual, expected, factor) {
  assert.ok(actual > expected / factor && actual < expected * factor, `${actual} should be about ${expected}`);
}

test("recognizes how the time grows", () => {
  const linear = forecast(measured([1000, 2000, 4000, 8000], (n) => n / 1000), 1e6);
  assertAbout(linear.milliseconds, 1000, 1.2);
  assert.equal(linear.isExponential, false);

  const quadratic = forecast(measured([1000, 2000, 4000, 8000], (n) => (n / 1000) ** 2), 1e6);
  assertAbout(quadratic.milliseconds, 1e6, 1.2);

  const exponential = forecast(measured([16, 18, 20, 22], (n) => 2 ** n / 1e5), 64);
  assertAbout(exponential.milliseconds, 2 ** 64 / 1e5, 1.5);
  assert.equal(exponential.isExponential, true);

  const digits = forecast(measured([4, 5, 6, 7], (n) => 10 ** n / 1e4), 19);
  assertAbout(digits.milliseconds, 1e15, 1.5);
});

test("inexact times of an exponential program do not look harmless", () => {
  const times = [0.47, 2.0, 6.1, 24];
  const points = [12, 14, 16, 18].map((size, index) => ({ size, milliseconds: times[index] }));
  const expected = forecast(points, 60);
  assert.equal(expected.isExponential, true);
  assertAbout(expected.milliseconds, 24 * 2 ** 42, 1.1);

  const digits = [0.4, 3, 31, 300].map((milliseconds, index) => ({ size: 4 + index, milliseconds }));
  assertAbout(forecast(digits, 19).milliseconds, 300 * 10 ** 12, 1.1);
});

test("two calls with smaller problems are not yet a doubling", () => {
  // Real measurements in a browser. Each additional step takes 1.618 times as long.
  const times = [0.07, 0.8, 9, 38];
  const points = [16, 20, 24, 27].map((size, index) => ({ size, milliseconds: times[index] }));
  assertAbout(forecast(points, 90).milliseconds / YEAR, 18_000, 1.1);
});

test("trying all orders is worse than exponential", () => {
  const factorial = (n) => (n <= 1 ? 1 : n * factorial(n - 1));
  const tours = measured([6, 7, 8, 9], (n) => factorial(n) / 1000);
  assertAbout(forecast(tours, 40).milliseconds, factorial(40) / 1000, 100);

  // Real measurements: Python in two browsers, and Rust.
  for (const [first, ...times] of [[6, 0.9, 5, 34, 218], [6, 0.6, 4, 28, 207], [7, 0.1, 0.7, 6, 54]]) {
    const points = times.map((milliseconds, index) => ({ size: first + index, milliseconds }));
    const years = forecast(points, 40).milliseconds / YEAR;
    assert.ok(years > 1e26 && years < 1e36, years + " years");
  }
});

test("a fast program stays fast", () => {
  const points = [16, 18, 20, 22].map((size) => ({ size, milliseconds: 0.002 }));
  assert.ok(forecast(points, 64).milliseconds < 1);
  assert.equal(forecast([], 10), null);
  assert.equal(forecast([{ size: 1, milliseconds: 5 }], 10), null);
});

test("times are easy to read", () => {
  const cases = [
    [0.2, "less than 1 ms"],
    [12.3, "12 ms"],
    [1234, "1.2 s"],
    [59_000, "59 s"],
    [10 * 60_000, "10 minutes"],
    [5 * 3_600_000, "5 hours"],
    [72 * 3_600_000, "3 days"],
    [36_512 * YEAR, "37,000 years"],
    [3.2e7 * YEAR, "32 million years"],
    [4.5e9 * YEAR, "4.5 billion years"],
    [2e32 * YEAR, "10³² years"],
  ];
  for (const [milliseconds, expected] of cases) {
    assert.equal(describeTime(milliseconds), expected);
  }
  assert.equal(isLongerThanTheUniverse(1e9 * YEAR), false);
  assert.equal(isLongerThanTheUniverse(1e11 * YEAR), true);
});

test("the outlook uses round numbers", () => {
  assert.deepEqual(largerSizes(1500, false), [10_000, 100_000, 1_000_000]);
  assert.deepEqual(largerSizes(30_000, false), [1_000_000, 10_000_000, 100_000_000]);
  assert.deepEqual(largerSizes(25, true), [35, 45, 65]);
});
