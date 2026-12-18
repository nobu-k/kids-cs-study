// Tests web/src/python_exec.ts under Pyodide in Node.js: the same runtime and
// harness the browser uses.
import assert from "node:assert/strict";
import { test } from "node:test";

import { loadPyodide } from "pyodide";

import { installHarness, runPython } from "../src/python_exec.js";

const pyodide = await loadPyodide();
installHarness(pyodide);

function run(code, stdin = "") {
  let stdout = "";
  let stderr = "";
  const exitCode = runPython(pyodide, {
    code,
    stdin,
    onStdout: (text) => {
      stdout += text;
    },
    onStderr: (text) => {
      stderr += text;
    },
  });
  return { exitCode, stdout, stderr };
}

test("prints to stdout", () => {
  assert.deepEqual(run("print('Hello, world!')"), {
    exitCode: 0,
    stdout: "Hello, world!\n",
    stderr: "",
  });
});

test("runs as __main__", () => {
  assert.equal(run("print(__name__)").stdout, "__main__\n");
});

test("reads stdin", () => {
  const code = "import sys\nfor line in sys.stdin:\n    print(line.strip().upper())";
  assert.equal(run(code, "a\nb\n").stdout, "A\nB\n");
});

test("input() reads lines and raises EOFError at the end", () => {
  const result = run("print(input())\nprint(input())", "only one line\n");
  assert.equal(result.stdout, "only one line\n");
  assert.equal(result.exitCode, 1);
  assert.match(result.stderr, /EOFError/);
});

test("uncaught exceptions print a traceback and exit with 1", () => {
  const result = run("def f():\n    raise ValueError('boom')\n\nf()");
  assert.equal(result.exitCode, 1);
  assert.match(result.stderr, /File "main.py", line 4/);
  assert.match(result.stderr, /ValueError: boom/);
  assert.doesNotMatch(result.stderr, /_cs_study_run/);
});

test("syntax errors are reported", () => {
  const result = run("print('unclosed'");
  assert.equal(result.exitCode, 1);
  assert.match(result.stderr, /SyntaxError/);
});

test("sys.exit sets the exit code", () => {
  assert.equal(run("import sys\nsys.exit(3)").exitCode, 3);
  assert.equal(run("raise SystemExit").exitCode, 0);
  assert.deepEqual(run("import sys\nsys.exit('bad input')"), {
    exitCode: 1,
    stdout: "",
    stderr: "bad input\n",
  });
});

test("runs do not share variables", () => {
  assert.equal(run("x = 1").exitCode, 0);
  assert.match(run("print(x)").stderr, /NameError/);
});

test("handles non-ASCII text", () => {
  assert.equal(run("print(input()[::-1])", "こんにちは\n").stdout, "はちにんこ\n");
});
