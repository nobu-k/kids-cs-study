// Tests that the service worker keeps all files of the site, and that each section has a page.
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

const isPage = (file) => file.endsWith("/index.html");

test("each topic and each section has a page", () => {
  const { topics } = JSON.parse(readFileSync(process.env.SITE + "/lessons.json", "utf8"));
  const paths = topics.flatMap(({ id, sections }) => [id, ...sections.flatMap((section) => [section.id, ...section.formerly].map((name) => id + "/" + name))]);
  const pages = filesIn("").filter(isPage);
  assert.deepEqual(pages.sort(), paths.map((path) => path + "/index.html").sort());
  for (const file of ["index.html", ...pages]) {
    const page = readFileSync(process.env.SITE + "/" + file, "utf8");
    const base = /<base href="([^"]*)" \/>/.exec(page)?.[1];
    assert.equal(new URL(base, "https://example.org/site/" + file).href, "https://example.org/site/", file);
    assert.ok(page.indexOf("<base") < page.search(/(src|href)="[^"]*\.\w+"/), file + ": the base must come first");
  }
});

test("the list contains all files that the page needs", () => {
  const files = filesIn("")
    .filter((file) => !file.endsWith(".map") && file !== "service_worker.js" && !isPage(file))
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
