// Checks the type annotations of a topic's Python programs with Pyright. Used by the
// python_types_test targets that topic() in //content:topic.bzl generates.
//
//   PROGRAMS  the programs, separated by spaces: paths relative to the runfiles
//             root, from $(rootpaths)
//
// The programs that students start with are wrong, so they only need to have types.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { basename, join } from "node:path";

const CONFIG = {
  pythonPlatform: "Linux",
  pythonVersion: "3.14",
  typeCheckingMode: "basic",
  reportMissingParameterType: "error",
  reportMissingTypeArgument: "error",
  // Where a node cannot be None, students should not have to prove it.
  reportOptionalIterable: "none",
  reportOptionalMemberAccess: "none",
  reportOptionalOperand: "none",
  reportOptionalSubscript: "none",
};

/**
 * Returns whether Pyright only complains that a value could be None, or that a list
 * of constant texts is not a list[str].
 */
function isTooStrict({ file, message, range, rule }) {
  if (message.includes("must return value on all code paths")) {
    // After a search that always finds something. Other functions return nothing at all.
    const [head, ...body] = programs.get(file).split("\n").slice(range.start.line);
    const indentation = head.search(/\S/);
    const length = body.findIndex((line) => line !== "" && !line.startsWith(")") && line.search(/\S/) <= indentation);
    return /^ *return \S/m.test(body.slice(0, length).join("\n"));
  }
  if (/^"None" is not iterable|"None" is incompatible with protocol/.test(message)) {
    return true;
  }
  if (rule === "reportOperatorIssue") {
    return message.includes("| None\"");
  }
  const simplified = (type) => type.replaceAll(" | None", "").replaceAll("LiteralString", "str");
  return [...message.matchAll(/"([^"]+)" is not assignable to (?:\w+ )*"([^"]+)"/g)].some(
    ([, actual, expected]) => simplified(actual) === simplified(expected),
  );
}

/** Returns whether the topic does not use this part of the language from its interpreter. */
function isAboutFunctions(program, { message }) {
  return program.includes("\ndef compile_expression(") && /for class "(Call|Function)"/.test(message);
}

const root = join(process.env.JS_BINARY__RUNFILES ?? "", "_main");
const folder = mkdtempSync(join(process.env.TEST_TMPDIR ?? "/tmp", "types-"));
const programs = new Map();
for (const path of process.env.PROGRAMS.split(" ")) {
  const copy = join(folder, basename(path));
  copyFileSync(existsSync(path) ? path : join(root, path), copy);
  programs.set(copy, readFileSync(copy, "utf8"));
}
writeFileSync(join(folder, "pyrightconfig.json"), JSON.stringify(CONFIG));

function runPyright() {
  const pyright = createRequire(import.meta.url).resolve("pyright");
  try {
    return execFileSync(process.execPath, [pyright, "--outputjson", "--project", folder], { encoding: "utf8", maxBuffer: 1e9 });
  } catch (error) {
    // Pyright ends with 1 if it has found something.
    if (error.status !== 1) {
      throw error;
    }
    return error.stdout;
  }
}

const { generalDiagnostics, summary } = JSON.parse(runPyright());
if (summary.filesAnalyzed !== programs.size) {
  throw new Error(`Pyright has checked ${summary.filesAnalyzed} of ${programs.size} programs`);
}

// Most code is in the programs of several sections. Each problem is shown only once.
const problems = new Map();
function report(file, line, message) {
  const code = programs.get(file).split("\n")[line].trim();
  const key = code + "\n    " + message.replaceAll("\n", "\n    ");
  problems.set(key, [...(problems.get(key) ?? []), `${basename(file)}:${line + 1}`]);
}

const isStarter = (file) => file.endsWith("_starter.py");
const placeOf = ({ file, range }) => file + ":" + range.start.line;
const ignored = new Set(generalDiagnostics.filter(isTooStrict).map(placeOf));
for (const diagnostic of generalDiagnostics) {
  const { file, message, range, rule } = diagnostic;
  // This message repeats another one for the same call.
  const isRepeated = message.startsWith("No overloads for") && ignored.has(placeOf(diagnostic));
  if (isStarter(file) && rule !== "reportMissingParameterType") {
    continue;
  }
  if (!isTooStrict(diagnostic) && !isRepeated && !isAboutFunctions(programs.get(file), diagnostic)) {
    report(file, range.start.line, message);
  }
}
for (const [file, program] of programs) {
  for (const { index } of program.matchAll(/^ *def (?!test_)\w+\((?:[^()]|\([^()]*\))*\):/gm)) {
    report(file, program.slice(0, index).split("\n").length - 1, "The type of the result is missing.");
  }
}

for (const [problem, places] of problems) {
  console.error(`${places[0]}${places.length > 1 ? ` and ${places.length - 1} more` : ""}: ${problem}\n`);
}
console.log(`${programs.size} programs, ${problems.size} problems`);
process.exit(problems.size > 0 ? 1 : 0);
