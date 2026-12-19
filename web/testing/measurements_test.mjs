// Tests web/src/measurements.ts and the numbers of web/src/chart.ts.
import assert from "node:assert/strict";
import { test } from "node:test";

import { formatTime, ticks } from "../src/chart.js";
import { MeasurementSink } from "../src/measurements.js";

function collect(chunks) {
  const output = [];
  let changes = 0;
  const sink = new MeasurementSink({ write: (stream, text) => output.push([stream, text]) }, () => (changes += 1));
  for (const [stream, text] of chunks) {
    sink.write(stream, text);
  }
  sink.finish();
  return { output, changes, measurements: sink.measurements };
}

test("collects the points of each series", () => {
  const { measurements, changes } = collect([
    ["stdout", "@chart\tTitle\tn\n@point\tfast\t10\t0.5\n"],
    ["stdout", "@point\tslow\t10\t2\n@point\tfast\t20\t1\n"],
  ]);
  assert.equal(changes, 4);
  assert.deepEqual(measurements, {
    title: "Title",
    sizeLabel: "n",
    isBounded: false,
    series: [
      { name: "fast", points: [{ size: 10, milliseconds: 0.5 }, { size: 20, milliseconds: 1 }] },
      { name: "slow", points: [{ size: 10, milliseconds: 2 }] },
    ],
  });
});

test("some measurements have no larger sizes", () => {
  assert.equal(collect([["stdout", "@bounded\n@chart\tTitle\tn\n"]]).measurements.isBounded, true);
});

test("lines can arrive in pieces", () => {
  const { measurements, output } = collect([
    ["stdout", "hello\n@poi"],
    ["stdout", "nt\ta\t1\t"],
    ["stdout", "3\nbye"],
  ]);
  assert.deepEqual(measurements.series, [{ name: "a", points: [{ size: 1, milliseconds: 3 }] }]);
  assert.deepEqual(output, [
    ["stdout", "hello\n"],
    ["stdout", "bye"],
  ]);
});

test("other output is passed on", () => {
  const { output, changes } = collect([
    ["stderr", "@chart\tx\ty\n"],
    ["stdout", "@point\ttoo few\n"],
  ]);
  assert.equal(changes, 0);
  assert.deepEqual(output, [
    ["stderr", "@chart\tx\ty\n"],
    ["stdout", "@point\ttoo few\n"],
  ]);
});

test("axes have round numbers", () => {
  assert.deepEqual(ticks(95, 5), [0, 20, 40, 60, 80, 100]);
  assert.deepEqual(ticks(0.23, 5), [0, 0.05, 0.1, 0.15, 0.2, 0.25]);
  assert.deepEqual(ticks(3000, 6), [0, 500, 1000, 1500, 2000, 2500, 3000]);
  assert.deepEqual(ticks(0, 5), [0, 1]);
});

test("times have two digits", () => {
  assert.equal(formatTime(123.4), "123");
  assert.equal(formatTime(12.34), "12");
  assert.equal(formatTime(0.01234), "0.012");
  assert.equal(formatTime(0), "0");
});
