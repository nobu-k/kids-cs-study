// Tests how SQL programs are run and checked (web/src/sql_program.ts).
import assert from "node:assert/strict";
import { test } from "node:test";

import { loadPyodide } from "pyodide";

import { installHarness, runPython } from "../src/python_exec.js";
import { sqlProgram } from "../src/sql_program.js";

const pyodide = await loadPyodide();
installHarness(pyodide);

const TABLES = "CREATE TABLE pet (name TEXT NOT NULL, age INTEGER);\nINSERT INTO pet VALUES ('Rex', 3), ('Tom', NULL);\n-- @query\n\n";

/** Runs a query with one test. Returns the exit code and the lines about the result. */
function check(query, test) {
  let output = "";
  const write = (text) => (output += text);
  const code = sqlProgram(TABLES + query + "\n-- @test it\n" + test);
  const exitCode = runPython(pyodide, { code, stdin: "", onStdout: write, onStderr: write });
  const lines = output.split("\n");
  return { exitCode, tables: lines.filter((line) => line.startsWith("@table")).length, problems: lines.filter((line) => line.startsWith("      ")).map((line) => line.trim()) };
}

test("the rows are compared without their order, unless it matters", () => {
  const reversed = "-- @expect\n-- name | age\n-- Tom | NULL\n-- Rex | 3\n";
  assert.deepEqual(check("SELECT * FROM pet;", reversed), { exitCode: 0, tables: 1, problems: [] });
  assert.deepEqual(check("SELECT * FROM pet", reversed.replace("expect", "expect in order")).problems, ["The rows are right, but not their order."]);
  assert.deepEqual(check("SELECT name AS n, age FROM pet", reversed.replace("expect", "expect named")).problems, ["The columns should have these names: name, age"]);
});

test("missing and wrong rows are counted", () => {
  const expected = "-- @expect\n-- name\n-- Rex\n-- Tom\n";
  assert.deepEqual(check("SELECT name FROM pet WHERE age > 1;", expected), { exitCode: 1, tables: 2, problems: ["1 row is missing."] });
  assert.deepEqual(check("SELECT name FROM pet UNION ALL SELECT 'Tom' FROM pet;", expected).problems, ["2 rows should not be there."]);
  assert.deepEqual(check("SELECT * FROM pet;", expected).problems, ["There should be 1 column, but there are 2."]);
  assert.deepEqual(check("-- nothing; yet\n", expected).problems, ["There is no SQL yet."]);
  assert.deepEqual(check("DELETE FROM pet;", expected).problems, ["This returns no table. Is there a SELECT?"]);
});

test("errors lead to the line", () => {
  assert.deepEqual(check("SELECT name\nFORM pet;", "").problems, ['near "pet": syntax error', "line 6"]);
  assert.deepEqual(check("SELECT name;\n\nSELECT 1;", "").problems, ["no such column: name", "line 5"]);
});

test("changes, rules and plans", () => {
  const rows = "-- @expect\n-- name\n-- Rex\n-- Tom\n-- Ute\n";
  assert.equal(check("INSERT INTO pet VALUES ('Ute', 1);", "-- @check SELECT name FROM pet\n" + rows).exitCode, 0);
  assert.equal(check("SELECT 1;", "-- @refuse INSERT INTO pet VALUES (NULL, 1)\n").exitCode, 0);
  assert.match(check("SELECT 1;", "-- @refuse INSERT INTO pet VALUES ('Ute', 1)\n").problems[0], /accepts this/);
  assert.equal(check("CREATE INDEX i ON pet (age);", "-- @plan SELECT name FROM pet WHERE age = 3\n-- @expect\n-- plan\n-- SEARCH pet USING INDEX i (age=?)\n").exitCode, 0);
});

test("a query without an end is stopped", () => {
  const { problems } = check("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n) SELECT COUNT(*) FROM n;", "");
  assert.match(problems[0], /does not finish/);
  assert.match(check("WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000) SELECT COUNT(*) FROM n;", "-- @steps 10\n").problems.at(-1), /10 are enough/);
});

test("without tests, all results are shown", () => {
  let output = "";
  const write = (text) => (output += text);
  const run = (query) => runPython(pyodide, { code: sqlProgram(TABLES + query), stdin: "", onStdout: write, onStderr: write });
  assert.equal(run("-- All pets.\nSELECT name FROM pet;\nDELETE FROM pet;\nSELECT COUNT(*) FROM pet"), 0);
  const tables = output.trim().split("\n").map((line) => line.split("\t"));
  assert.deepEqual(tables.map((table) => table[1]), ["SELECT name FROM pet;", "DELETE FROM pet;", "SELECT COUNT(*) FROM pet"]);
  assert.equal(JSON.parse(tables[1][2]).columns[0], "changed rows");
  assert.deepEqual(JSON.parse(tables[2][2]).rows, [["0"]]);
  output = "";
  assert.equal(run("SELECT name FROM pet;\nSELECT nme FROM pet;"), 1);
  assert.match(output, /FAIL  your SQL\n {6}no such column: nme\n {8}line 6/);
});
