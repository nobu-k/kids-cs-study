// Checks a section's Python programs under Pyodide, the runtime used in the
// browser. Used by the *_python_test targets that topic() in //content:topic.bzl
// generates. Inputs (paths relative to the runfiles root, from $(rootpath)):
//
//   SECTION_LANGUAGE         "python" or "sql", which Python runs with its database engine
//   SECTION_SOLUTION         the program with the solution; must exit with code 0
//   SECTION_EXPECTED_OUTPUT  (optional) file with its exact standard output
//   SECTION_STARTER          (optional) the program students start with; its
//                            tests must fail, or never finish in check_finishes
//                            (see //content/harness)
//   SECTION_MEASURE          (optional) the program that measures the solution;
//                            must print measurements for the chart
//
// The Rust counterpart is //tools/section_test.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";

import { loadPyodide } from "pyodide";

import { describeTime, forecast } from "../src/forecast.js";
import { installHarness, runPython } from "../src/python_exec.js";
import { sqlProgram } from "../src/sql_program.js";

/** A program that has not printed anything for this time is too slow. */
const PATIENCE_MS = 5000;
/** A program that does not finish must be hopeless, and not only slow. */
const HOPELESS_MS = 10 * 60 * 1000;

/** Reads the file named by an environment variable, or returns null if it is not set. */
function readInput(name) {
  const path = process.env[name];
  if (!path) {
    return null;
  }
  const inRunfiles = join(process.env.JS_BINARY__RUNFILES ?? "", "_main", path);
  return readFileSync(existsSync(path) ? path : inRunfiles, "utf8");
}

/** Reads a program, and turns it into one for Python. */
function readProgram(name) {
  const code = readInput(name);
  return code !== null && process.env.SECTION_LANGUAGE === "sql" ? sqlProgram(code) : code;
}

function fail(message) {
  console.error("FAIL: " + message);
  process.exit(1);
}

const pyodide = await loadPyodide();
installHarness(pyodide);

if (!isMainThread) {
  // Runs a program that the main thread can stop.
  const onStdout = (text) => parentPort.postMessage({ text });
  const exitCode = runPython(pyodide, { code: workerData, stdin: "", onStdout, onStderr: onStdout });
  parentPort.postMessage({ exitCode });
  process.exit();
}

/**
 * Runs the program that students start with. If it does not finish for a large
 * input, it is stopped, and the result is null.
 */
function runStarter(code) {
  return new Promise((resolve) => {
    const worker = new Worker(new URL(import.meta.url), { workerData: code });
    let stdout = "";
    let timer;
    const stop = (result) => {
      clearTimeout(timer);
      worker.terminate();
      console.log("Starter:\n" + stdout);
      resolve(result);
    };
    const giveUp = () => {
      const lines = stdout.trimEnd().split("\n").map((line) => line.split("\t"));
      const [command, name, size] = lines.at(-1);
      if (command !== "@try") {
        fail("the starter code hangs outside of check_finishes");
      }
      const tried = lines.filter(([other, otherName]) => other === "@try" && otherName === name).map((line) => Number(line[2]));
      const times = lines.filter(([other]) => other === "@time").map((line) => Number(line[1]));
      const points = times.map((milliseconds, index) => ({ size: tried[index], milliseconds }));
      const expected = forecast(points, Number(size))?.milliseconds ?? 0;
      stdout += "(stopped, would take " + describeTime(expected) + ")\n";
      if (expected < HOPELESS_MS) {
        fail("the starter code is too slow, but would finish after " + describeTime(expected));
      }
      stop(null);
    };
    worker.on("error", (error) => fail("the starter code crashed: " + error));
    worker.on("message", ({ text, exitCode }) => {
      clearTimeout(timer);
      if (text !== undefined) {
        stdout += text;
        timer = setTimeout(giveUp, PATIENCE_MS);
      } else {
        stop({ exitCode, stdout });
      }
    });
  });
}

function run(title, code) {
  let stdout = "";
  let stderr = "";
  const exitCode = runPython(pyodide, {
    code,
    stdin: "",
    onStdout: (text) => {
      stdout += text;
    },
    onStderr: (text) => {
      stderr += text;
    },
  });
  console.log(title + ":\n" + stdout + stderr);
  return { exitCode, stdout };
}

const solution = readProgram("SECTION_SOLUTION") ?? fail("SECTION_SOLUTION is not set");
const result = run("Solution", solution);
if (result.exitCode !== 0) {
  fail("the solution ended with exit code " + result.exitCode);
}
const expected = readInput("SECTION_EXPECTED_OUTPUT");
if (expected !== null && result.stdout !== expected) {
  fail("the solution did not print the expected output:\n" + expected);
}

const starter = readProgram("SECTION_STARTER");
if (starter !== null) {
  // Most programs are so fast that they need no worker, which would have to load Python again.
  const mayHang = starter.slice(0, starter.lastIndexOf("def check_finishes(")).includes("check_finishes(");
  const result = mayHang ? await runStarter(starter) : run("Starter", starter);
  if (result !== null && (result.exitCode !== 1 || !result.stdout.includes("FAIL  "))) {
    fail("the tests must fail with the starter code, but it ended with exit code " + result.exitCode);
  }
}

const measure = readInput("SECTION_MEASURE");
if (measure !== null) {
  const { exitCode, stdout } = run("Measurements", measure);
  const points = stdout.split("\n").filter((line) => line.startsWith("@point\t"));
  if (exitCode !== 0 || !stdout.includes("@chart\t") || points.length < 2) {
    fail("the program must print a chart with measurements; it ended with exit code " + exitCode);
  }
}
