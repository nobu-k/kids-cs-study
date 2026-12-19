/**
 * The output panel. Shows the report of the tests (see //content/harness) as a
 * list with marks, and turns line numbers into links to the program.
 */
import { AttemptsView } from "./attempts.js";
import { comparison } from "./comparison.js";
import { create } from "./dom.js";
import { explain } from "./explanations.js";
import { PicturesView } from "./pictures.js";
import { resultTable } from "./result_table.js";
import type { OutputSink, OutputStream } from "./runner.js";

/** The output panel keeps at most this many characters. */
const MAX_OUTPUT_CHARS = 200_000;

/** The harness indents what it says about a failed test. */
const DETAIL_INDENT = "      ";

export interface TestCounts {
  passed: number;
  all: number;
}

export interface OutputHandlers {
  /** Called when the user clicks on the number of a line of the program. */
  onLine(line: number): void;
  /** Called when the user wants to see the steps of a test, which has this title. */
  onSteps(test: string): void;
}

export class OutputView implements OutputSink {
  private readonly root: HTMLElement;
  private readonly handlers: OutputHandlers;
  private length = 0;
  private full = false;
  private last: { stream: OutputStream; element: HTMLElement } | null = null;
  /** A line whose end is still missing. It is visible already. */
  private partial: { stream: OutputStream; text: string; element: HTMLElement } | null = null;
  /** The test to which the next lines belong. */
  private test: { element: HTMLElement; failed: boolean } | null = null;
  /** The value of an "expected" line, which belongs to the line after it. */
  private expected: string | null = null;
  /** Whether the current message is an error and not, for example, a warning. */
  private isError = true;
  /** The beginning of the compiler's first error. */
  private firstError: HTMLElement | null = null;
  /** The explanations that are visible already. */
  private readonly explained = new Set<string>();
  private readonly errors = new Set<number>();
  private readonly results = new Map<string, boolean>();
  /** Whether the steps of tests can be shown. */
  canStep = false;
  private tests: TestCounts | null = null;
  /** What the user waits for. */
  private waiting: HTMLElement | null = null;
  /** The inputs that the current test tries. */
  private attempts: AttemptsView | null = null;
  /** The pictures that the current test draws. */
  private pictures: PicturesView | null = null;
  /** The tables that the current test shows, side by side. */
  private tables: HTMLElement | null = null;
  /** All pictures since the last call of clear(). */
  private readonly allPictures: PicturesView[] = [];

  constructor(root: HTMLElement, handlers: OutputHandlers) {
    this.root = root;
    this.handlers = handlers;
  }

  /** The lines of the program that error messages refer to. */
  get errorLines(): number[] {
    return [...this.errors];
  }

  /** How many tests have passed, if the program has run all tests. */
  get testCounts(): TestCounts | null {
    return this.tests;
  }

  /** Whether each test has passed, by its title. */
  get testResults(): ReadonlyMap<string, boolean> {
    return this.results;
  }

  clear(): void {
    this.root.replaceChildren();
    this.length = 0;
    this.full = false;
    this.last = null;
    this.partial = null;
    this.test = null;
    this.expected = null;
    this.isError = true;
    this.firstError = null;
    this.errors.clear();
    this.results.clear();
    this.explained.clear();
    this.tests = null;
    this.waiting = null;
    this.attempts?.stop();
    this.attempts = null;
    this.allPictures.forEach((pictures) => pictures.stop());
    this.allPictures.length = 0;
    this.pictures = null;
    this.tables = null;
  }

  wait(text: string): void {
    this.waiting?.remove();
    this.waiting = create("span", "stream-info", text);
    this.root.append(this.waiting);
  }

  write(stream: OutputStream, text: string): void {
    if (text === "" || this.full) {
      return;
    }
    this.endWaiting();
    const room = MAX_OUTPUT_CHARS - this.length;
    if (text.length > room) {
      this.writeLines(stream, text.slice(0, room));
      this.writeLines("info", "\n[output truncated]\n");
      this.full = true;
    } else {
      this.writeLines(stream, text);
      this.length += text.length;
    }
    this.root.scrollTop = this.root.scrollHeight;
  }

  /** Is called when the program has ended. */
  finish(): void {
    this.endWaiting();
    this.attempts?.stop();
    this.endPictures();
    // Students should look at the first problem first.
    const first = this.root.querySelector<HTMLElement>(".test.failed") ?? this.firstError;
    if (first !== null) {
      this.root.scrollTop += first.getBoundingClientRect().top - this.root.getBoundingClientRect().top - 12;
    }
  }

  private endPictures(): void {
    this.pictures?.finish();
    this.pictures = null;
  }

  private endWaiting(): void {
    this.waiting?.remove();
    this.waiting = null;
  }

  private writeLines(stream: OutputStream, text: string): void {
    let beginning = "";
    if (this.partial !== null) {
      this.partial.element.remove();
      if (this.partial.stream === stream) {
        beginning = this.partial.text;
      } else {
        this.append(this.partial.stream, this.partial.text);
      }
      this.partial = null;
    }
    const lines = (beginning + text).split("\n");
    const rest = lines.pop() ?? "";
    let plain = "";
    for (const line of lines) {
      const special = stream === "stdout" ? this.reportLine(line) : stream === "stderr" ? this.messageLine(line) : null;
      if (special === null) {
        plain += line + "\n";
      } else {
        this.append(stream, plain);
        plain = "";
        special();
      }
    }
    this.append(stream, plain);
    if (rest !== "") {
      const element = create("span", "stream-" + stream, rest);
      this.root.append(element);
      this.partial = { stream, text: rest, element };
    }
  }

  /** Appends normal text. Consecutive text of the same stream shares one element. */
  private append(stream: OutputStream, text: string): void {
    if (text === "") {
      return;
    }
    if (this.last === null || this.last.stream !== stream || this.last.element !== this.root.lastElementChild) {
      const element = create("span", "stream-" + stream);
      this.root.append(element);
      this.last = { stream, element };
    }
    this.last.element.append(text);
    this.test = null;
  }

  /** Returns how to show a line of the tests' report, or null if it is another line. */
  private reportLine(line: string): (() => void) | null {
    const [command, name = "", size] = line.split("\t");
    if (command === "@try" && size !== undefined) {
      return () => {
        if (this.attempts === null) {
          this.attempts = new AttemptsView(name);
          this.root.append(this.attempts.element);
        }
        this.attempts.begin(Number(size));
      };
    }
    if (command === "@picture" && size !== undefined) {
      return () => {
        // The limit is for texts. Pictures need more characters, but less room.
        this.length -= line.length;
        if (this.pictures === null) {
          this.pictures = new PicturesView();
          this.allPictures.push(this.pictures);
          this.root.append(this.pictures.element);
        }
        this.pictures.add(name, size);
      };
    }
    if (command === "@table" && size !== undefined) {
      const table = resultTable(name, size);
      return table === null ? null : () => this.addTable(table);
    }
    if (command === "@time" && this.attempts !== null) {
      return () => this.attempts?.end(Number(name));
    }
    const test = /^(ok {4}|FAIL {2})(.+)$/.exec(line);
    if (test !== null) {
      const failed = test[1] === "FAIL  ";
      return () => this.addTest(test[2] as string, failed);
    }
    const counts = /^(?:(\d+) of |All )(\d+) tests? passed\.$/.exec(line);
    if (counts !== null) {
      return () => {
        const all = Number(counts[2]);
        this.tests = { passed: counts[1] === undefined ? all : Number(counts[1]), all };
        this.root.append(create("div", "test-summary " + (this.tests.passed === all ? "ok" : "failed"), line));
      };
    }
    if (this.test !== null && line === "") {
      // The empty line at the end of the report.
      return () => undefined;
    }
    if (this.test?.failed && line.startsWith(DETAIL_INDENT)) {
      return () => this.addDetail(line.slice(DETAIL_INDENT.length));
    }
    return null;
  }

  private addTable(table: HTMLElement): void {
    if (this.tables === null) {
      this.tables = create("div", "result-tables");
      this.root.append(this.tables);
    }
    this.tables.append(table);
  }

  private addTest(name: string, failed: boolean): void {
    // Only the first failed test is unfolded.
    const isFirst = this.root.querySelector(".test.failed") === null;
    const element = create(failed ? "details" : "div", "test " + (failed ? "failed" : "ok"));
    element.toggleAttribute("open", failed && isFirst);
    const mark = create("span", "test-mark", failed ? "✗" : "✓");
    mark.setAttribute("role", "img");
    mark.setAttribute("aria-label", failed ? "failed:" : "passed:");
    const heading = failed ? create("summary") : element;
    heading.append(mark, create("span", "test-name", name));
    if (failed) {
      element.append(heading);
      if (this.canStep) {
        const button = create("button", "step-button", "Step through");
        button.type = "button";
        button.title = "Watch your code run line by line in this test";
        button.addEventListener("click", () => this.handlers.onSteps(name));
        element.append(button);
      }
    }
    this.results.set(name, !failed);
    this.attempts?.endTest();
    this.attempts = null;
    this.tables = null;
    this.endPictures();
    this.root.append(element);
    this.test = { element, failed };
    this.expected = null;
  }

  private addDetail(line: string): void {
    const parent = this.test?.element as HTMLElement;
    const value = /^ {2}(expected|got) +(.*)$/.exec(line);
    if (value?.[1] === "expected") {
      this.expected = value[2] as string;
      return;
    }
    if (value !== null && this.expected !== null) {
      parent.append(comparison(this.expected, value[2] as string));
      this.expected = null;
      return;
    }
    const detail = create("div", "test-detail");
    detail.append(...this.withLinks(line.trimStart(), /^line (\d+)/));
    parent.append(detail);
    const explanation = explain(line);
    if (explanation !== null) {
      parent.append(explanationView(explanation));
    }
  }

  /** Returns how to show a line of an error message that refers to the program, or null. */
  private messageLine(line: string): (() => void) | null {
    const heading = /^(error|warning|help|note)\b/.exec(line);
    if (heading !== null) {
      this.isError = heading[1] === "error";
    }
    const place = /main\.(?:py", line |rs:)(\d+)/;
    const explanation = explain(line);
    const isNew = explanation !== null && !this.explained.has(explanation);
    const isFirstError = heading?.[1] === "error" && this.firstError === null;
    if (!place.test(line) && !isNew && !isFirstError) {
      return null;
    }
    return () => {
      const element = create("span", "stream-stderr");
      element.append(...this.withLinks(line, place), "\n");
      this.root.append(element);
      if (isFirstError) {
        this.firstError = element;
      }
      if (isNew) {
        this.explained.add(explanation);
        this.root.append(explanationView(explanation));
      }
    };
  }

  /** The text as nodes. The number that `pattern` finds becomes a link. */
  private withLinks(text: string, pattern: RegExp): Node[] {
    const match = pattern.exec(text);
    if (match === null) {
      return [document.createTextNode(text)];
    }
    const line = Number(match[1]);
    if (this.isError) {
      this.errors.add(line);
    }
    const end = match.index + match[0].length;
    const start = /line \d+$/.test(match[0]) ? end - ("line " + match[1]).length : match.index;
    const link = create("button", "line-link", text.slice(start, end));
    link.type = "button";
    link.title = "Show this line";
    link.addEventListener("click", () => this.handlers.onLine(line));
    return [document.createTextNode(text.slice(0, start)), link, document.createTextNode(text.slice(end))];
  }
}

function explanationView(explanation: string): HTMLElement {
  const element = create("div", "explanation");
  explanation.split("`").forEach((text, index) => {
    element.append(index % 2 === 0 ? text : create("code", "", text));
  });
  return element;
}
