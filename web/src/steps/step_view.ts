/** Shows what the student's code does, step by step: the variables, and a picture of the objects. */
import { StepControls } from "../animation/controls.js";
import { Picture } from "../animation/picture.js";
import type { Frame } from "../animation/scene.js";
import { create } from "../dom.js";
import { testTitle } from "../lessons.js";
import { drawStep } from "./drawing.js";
import type { Step, Trace, Value } from "./trace.js";

/** Wide pictures can be scrolled instead of being too small to read. */
const MIN_SCALE = 0.6;

export interface StepViewHandlers {
  /** Called with the line that comes next, or null when the steps are closed. */
  onLine(line: number | null): void;
  /** Called when the user wants to see the steps of another test. */
  onTest(test: string): void;
  /** Called when the user clicks on the number of a line. */
  onShowLine(line: number): void;
}

export class StepView {
  private readonly root: HTMLElement;
  private readonly handlers: StepViewHandlers;
  private readonly controls = new StepControls("your code", (index, duration) => this.showStep(index, duration));
  private readonly tests = create("select");
  private readonly calls = create("div", "steps-calls");
  private readonly caption = create("p", "steps-caption");
  private readonly variables = create("dl", "steps-variables");
  private readonly picture = new Picture();
  private readonly pictureBox = create("div", "steps-picture");
  private trace: Trace | null = null;
  private frames: Frame[] = [];

  constructor(root: HTMLElement, handlers: StepViewHandlers) {
    this.root = root;
    this.handlers = handlers;
    this.tests.setAttribute("aria-label", "Test");
    this.tests.addEventListener("change", () => handlers.onTest(this.tests.value));
    const close = create("button", "", "Close");
    close.type = "button";
    close.addEventListener("click", () => this.hide());
    const heading = create("div", "steps-heading");
    heading.append(create("h3", "", "Your code, step by step"), this.tests, close);
    const top = create("div", "steps-top");
    top.append(heading, this.controls.element);
    this.caption.setAttribute("aria-live", "polite");
    this.pictureBox.append(this.picture.element);
    root.replaceChildren(top, this.calls, this.caption, this.variables, this.pictureBox);
  }

  get isVisible(): boolean {
    return !this.root.hidden;
  }

  /** Shows the first step. `test` is the one of `tests` that was run, or null for a program without tests. */
  show(trace: Trace, tests: string[], test: string | null): void {
    this.trace = trace;
    this.tests.hidden = test === null;
    this.tests.replaceChildren(
      ...tests.map((name) => {
        const option = create("option", "", testTitle(name));
        option.value = name;
        return option;
      }),
    );
    this.tests.value = test ?? "";
    this.frames = trace.steps.map((step, index) => drawStep(step, trace.steps[index - 1] ?? null));
    this.pictureBox.hidden = this.frames.every((frame) => frame.shapes.length === 0);
    if (!this.pictureBox.hidden) {
      const frames = this.frames.filter((frame) => frame.shapes.length > 0);
      this.picture.prepare(frames, MIN_SCALE);
    }
    this.root.hidden = false;
    this.controls.load(Math.max(1, trace.steps.length));
    this.controls.focus();
  }

  hide(): void {
    if (this.isVisible) {
      this.controls.pause();
      this.root.hidden = true;
      this.trace = null;
      this.handlers.onLine(null);
    }
  }

  private showStep(index: number, duration: number): void {
    const trace = this.trace;
    if (trace === null) {
      return;
    }
    const step = trace.steps[index];
    const isLast = index >= trace.steps.length - 1;
    this.caption.replaceChildren();
    if (step === undefined) {
      this.caption.append("Nothing here uses your code. ");
      this.calls.replaceChildren();
      this.variables.replaceChildren();
      this.handlers.onLine(null);
    } else {
      this.showCalls(step);
      this.caption.append(describeStep(step, trace.steps[index - 1] ?? null) + " ");
      this.showVariables(step, trace.steps[index - 1] ?? null);
      this.picture.show(this.frames[index] as Frame, duration);
      this.handlers.onLine(step.line);
    }
    if (isLast) {
      this.caption.append(outcome(trace, !this.tests.hidden));
    }
  }

  private showCalls(step: Step): void {
    const parts: Node[] = [];
    if (step.caller !== undefined) {
      const [line, text] = step.caller;
      const link = create("button", "line-link", "line " + line);
      link.type = "button";
      link.addEventListener("click", () => this.handlers.onShowLine(line));
      parts.push(link, create("code", "", text));
    }
    for (const call of step.stack) {
      parts.push(create("span", "arrow", "›"), create("code", "", call));
    }
    this.calls.replaceChildren(...parts);
  }

  private showVariables(step: Step, before: Step | null): void {
    const old = new Map(before === null ? [] : namedValues(before));
    const isSameCall = before !== null && before.stack.length === step.stack.length && before.event === "line";
    this.variables.replaceChildren(
      ...namedValues(step).map(([name, value]) => {
        const item = create("div", isSameCall && old.get(name) !== value ? "changed" : "");
        item.append(create("dt", "", name), create("dd", "", value));
        return item;
      }),
    );
  }
}

/** The variables, and the simple fields of `self`, with their values as texts. */
function namedValues(step: Step): [name: string, value: string][] {
  const textOf = (value: Value): string => (typeof value === "string" ? value : (step.heap[value]?.text ?? "..."));
  return step.variables.flatMap(([name, value]): [string, string][] => {
    const object = typeof value === "number" ? step.heap[value] : undefined;
    if (name !== "self" || object === undefined) {
      return [[name, textOf(value)]];
    }
    // Lists and other objects are in the picture.
    const simple = (object.fields ?? []).filter((field) => typeof field[1] === "string");
    return simple.map(([field, content]) => ["self." + field, textOf(content)]);
  });
}

function describeStep(step: Step, before: Step | null): string {
  const call = step.stack[step.stack.length - 1] ?? "The program";
  if (step.event === "raise") {
    return call + " ends with an error. " + step.message;
  }
  if (step.event === "return") {
    const result = typeof step.result === "number" ? step.heap[step.result]?.text : step.result;
    return call + (result === undefined || result === "None" ? " is done." : " returns " + result + ".");
  }
  const isNewCall = before === null || step.stack.length > before.stack.length || before.event !== "line";
  const begins = isNewCall && (before === null || step.stack.length >= before.stack.length);
  return (begins && step.stack.length > 0 ? call + " begins. " : "") + "Next: line " + step.line + ".";
}

/** How the test ended, after the last step. */
function outcome(trace: Trace, isTest: boolean): HTMLElement {
  const name = isTest ? "test" : "program";
  switch (trace.end) {
    case "passed":
      return create("strong", "ok", "The " + name + (isTest ? " has passed." : " has ended."));
    case "stopped":
      return create(
        "strong",
        "",
        "The " + name + " has not ended here, but only the first steps are shown. If this surprises you, look for a loop that never ends.",
      );
    case "failed": {
      const message = trace.message.split(/\s*\n\s*/).join(" ").replace(/ got +/, ", got ");
      return create("strong", "failed", "The " + name + " fails: " + message);
    }
  }
}
