// Tests that the service worker keeps all files of the site.
import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { test } from "node:test";

import { SITE_FILES } from "../src/site_files.js";

/** The files in the directory and in those inside of it, relative to the site. */
function filesIn(directory) {
  return readdirSync(process.env.SITE + "/" + directory).flatMap((name) => {
    const path = directory + name;
    return statSync(process.env.SITE + "/" + path).isDirectory() ? filesIn(path + "/") : [path];
  });
}

test("the list contains all files that the page needs", () => {
  const files = filesIn("")
    .filter((file) => !file.endsWith(".map") && file !== "service_worker.js")
    .map((file) => (file === "index.html" ? "./" : file));
  assert.deepEqual(files.sort(), [...SITE_FILES].sort());
});

test("the licenses are those of the Pyodide version in the site", () => {
  const read = (name) => readFileSync(process.env.SITE + "/" + name, "utf8");
  const { python } = JSON.parse(read("pyodide/pyodide-lock.json")).info;
  const licenses = read("licenses.txt");
  const pyodide = /^Pyodide ([\d.]+),/m.exec(licenses)?.[1] ?? "missing";
  assert.ok(read("pyodide/pyodide.mjs").includes('"' + pyodide + '"'), "web/licenses.txt is for another version of Pyodide: " + pyodide);
  assert.ok(licenses.includes("\nPython " + python + "\n"), "update web/licenses.txt for Python " + python);
});
