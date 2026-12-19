// A page with the complete app, for tests: the DOM comes from jsdom, the content
// from //content:lessons, and Python runs in Pyodide in this process instead of a
// Web Worker.
import { readFileSync } from "node:fs";

import { JSDOM } from "jsdom";
import { loadPyodide } from "pyodide";

import { installHarness, runPython, tracePython } from "../src/python_exec.js";

// Unlike browsers, jsdom applies a relative base again when the address changes.
const html = readFileSync(new URL("../index.html", import.meta.url), "utf8").replace('<base href="./" />', '<base href="http://localhost/" />');
const lessonsJson = readFileSync(process.env.LESSONS, "utf8");

export const lessons = JSON.parse(lessonsJson);

/** Returns a section of the course. */
export function sectionOf(path) {
  const [topicId, sectionId] = path.split("/");
  return lessons.topics.find((topic) => topic.id === topicId).sections.find((section) => section.id === sectionId);
}

let pyodide;

/** Takes the place of python_worker.ts. */
class FakeWorker {
  constructor() {
    pyodide ??= loadPyodide().then((instance) => {
      installHarness(instance);
      return instance;
    });
    pyodide.then(() => this.reply({ type: "ready", pyodideVersion: "1", pythonVersion: "3" }));
  }

  async postMessage(request) {
    const instance = await pyodide;
    if (request.type === "trace") {
      let trace = null;
      try {
        trace = tracePython(instance, request);
      } catch {
        // Not a valid program.
      }
      this.reply({ type: "traced", id: request.id, trace });
      return;
    }
    const output = (stream) => (text) => this.reply({ type: "output", id: request.id, chunks: [{ stream, text }] });
    const exitCode = runPython(instance, { ...request, onStdout: output("stdout"), onStderr: output("stderr") });
    this.reply({ type: "done", id: request.id, exitCode, durationMs: 1 });
  }

  reply(data) {
    setTimeout(() => this.onmessage?.({ data }), 0);
  }

  terminate() {
    this.onmessage = null;
  }
}

/** Opens the app at an address such as "vector/push/". `stored` is what is in localStorage already. */
export async function openPage(address = "", stored = {}) {
  const dom = new JSDOM(html, { url: "http://localhost/" + address, pretendToBeVisual: true });
  const { window } = dom;
  for (const [key, value] of Object.entries(stored)) {
    window.localStorage.setItem(key, value);
  }
  // What jsdom lacks.
  window.matchMedia = () => ({ matches: true, addEventListener() {} });
  window.scrollTo = () => undefined;
  window.Element.prototype.scrollIntoView = () => undefined;
  window.document.execCommand = () => false;
  const names = ["window", "document", "location", "history", "localStorage", "Event", "HTMLElement", "Element", "Node"];
  for (const name of names) {
    Object.defineProperty(globalThis, name, { value: name === "window" ? window : window[name], configurable: true, writable: true });
  }
  globalThis.Worker = FakeWorker;
  globalThis.fetch = async (url) =>
    url === "lessons.json" ? new Response(lessonsJson) : new Response("not found", { status: 404 });
  // A new copy of the app for every page.
  openPage.count = (openPage.count ?? 0) + 1;
  await import("../src/main.js?page=" + openPage.count);
  const page = new Page(dom);
  await page.until(() => page.isVisible("#home") || page.text("#lesson-title") !== "Loading...");
  return page;
}

class Page {
  constructor(dom) {
    this.dom = dom;
    this.window = dom.window;
    this.document = dom.window.document;
  }

  find(selector) {
    const element = this.document.querySelector(selector);
    if (element === null) {
      throw new Error("There is no " + selector);
    }
    return element;
  }

  all(selector) {
    return [...this.document.querySelectorAll(selector)];
  }

  text(selector) {
    return this.find(selector).textContent;
  }

  /** Whether the element exists and neither it nor anything around it is hidden. */
  isVisible(selector) {
    const element = this.document.querySelector(selector);
    return element !== null && element.closest("[hidden]") === null;
  }

  click(selector) {
    this.find(selector).click();
  }

  /** The button with this text. */
  button(text) {
    const found = this.all("button").find((button) => button.textContent.includes(text));
    if (found === undefined) {
      throw new Error("There is no button " + text);
    }
    return found;
  }

  /** Changes an input as a user does. */
  enter(selector, value, event = "input") {
    const element = this.find(selector);
    element.value = value;
    element.dispatchEvent(new this.window.Event(event, { bubbles: true }));
  }

  async until(condition) {
    for (let i = 0; i < 2000; i += 1) {
      if (condition()) {
        return;
      }
      await new Promise((resolve) => setTimeout(resolve, 10));
    }
    throw new Error("Waited too long for " + condition);
  }

  async open(path) {
    this.click('#sidebar a[href="' + path + '/"]');
    const title = sectionOf(path).title;
    await this.until(() => this.text("#lesson-title") === title);
  }

  /** Runs the program and waits for the result. */
  async run(button = "#run") {
    await this.until(() => !this.find("#run").disabled);
    this.click(button);
    await this.until(() => this.find("#stop").disabled);
    return this.text("#output");
  }
}
