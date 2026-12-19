// Checks a section's Python programs under Pyodide, the runtime used in the
// browser. Used by the *_python_test targets that topic() in //content:topic.bzl
// generates. Inputs (paths relative to the runfiles root, from $(rootpath)):
//
//   SECTION_SOLUTION         the program with the solution; must exit with code 0
//   SECTION_EXPECTED_OUTPUT  (optional) file with its exact standard output
//   SECTION_STARTER          (optional) the program students start with; its
//                            tests must fail
//   SECTION_MEASURE          (optional) the program that measures the solution;
//                            must print measurements for the chart
//
// The Rust counterpart is //tools/section_test.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { loadPyodide } from "pyodide";

import { installHarness, runPython } from "../src/python_exec.js";

/** Reads the file named by an environment variable, or returns null if it is not set. */
function readInput(name) {
  const path = process.env[name];
  if (!path) {
    return null;
  }
  const inRunfiles = join(process.env.JS_BINARY__RUNFILES ?? "", "_main", path);
  return readFileSync(existsSync(path) ? path : inRunfiles, "utf8");
}

function fail(message) {
  console.error("FAIL: " + message);
  process.exit(1);
}

const pyodide = await loadPyodide();
installHarness(pyodide);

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

const solution = readInput("SECTION_SOLUTION") ?? fail("SECTION_SOLUTION is not set");
const result = run("Solution", solution);
if (result.exitCode !== 0) {
  fail("the solution ended with exit code " + result.exitCode);
}
const expected = readInput("SECTION_EXPECTED_OUTPUT");
if (expected !== null && result.stdout !== expected) {
  fail("the solution did not print the expected output:\n" + expected);
}

const starter = readInput("SECTION_STARTER");
if (starter !== null) {
  const { exitCode, stdout } = run("Starter", starter);
  if (exitCode !== 1 || !stdout.includes("FAIL  ")) {
    fail("the tests must fail with the starter code, but it ended with exit code " + exitCode);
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
