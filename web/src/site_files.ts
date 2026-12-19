/**
 * The files of the site that the page needs, see //web:site. The service worker
 * keeps a copy of them. A test checks that the list is complete.
 */
export const SITE_FILES: readonly string[] = [
  "./",
  "app/main.js",
  "app/python_worker.js",
  "favicon.svg",
  "lessons.json",
  "licenses.txt",
  "pyodide/pyodide-lock.json",
  "pyodide/pyodide.asm.mjs",
  "pyodide/pyodide.asm.wasm",
  "pyodide/pyodide.mjs",
  "pyodide/python_stdlib.zip",
  "style.css",
];
