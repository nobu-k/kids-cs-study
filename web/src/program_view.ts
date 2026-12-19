/**
 * Shows a section's program: the exercise in an editor, and the code around it
 * read-only and mostly folded, so that students can focus on their part.
 *
 * Lines are numbered as in the complete program, because that is what error
 * messages refer to.
 */
import { create } from "./dom.js";
import { colorEditor, enhanceEditor } from "./editor.js";
import { highlighted } from "./highlight.js";
import type { Segment } from "./lessons.js";
import { completeLines, lineCount, lineNumbers } from "./lines.js";

/** The editor is at least this many lines high. */
const MIN_EDITOR_LINES = 5;

interface Row {
  kind: Segment["kind"];
  element: HTMLElement;
  gutter: HTMLElement;
  /** Contains the lines, and the marks on them. */
  lines: HTMLElement;
  /** The number of the row's first line. */
  first: number;
  /** Shows which lines a folded segment has. */
  range: HTMLElement | null;
  /** The row's code: complete lines. */
  code(): string;
}

export interface ProgramViewHandlers {
  /** Called when the user changed the exercise. */
  onEdit(): void;
  /** Called when the user asks to run the program from within the editor. */
  onRun(): void;
}

export class ProgramView {
  private readonly root: HTMLElement;
  private readonly handlers: ProgramViewHandlers;
  private rows: Row[] = [];
  private editor: HTMLTextAreaElement | null = null;
  private updateColors: () => void = () => undefined;
  private marks: HTMLElement[] = [];
  private current: HTMLElement | null = null;

  constructor(root: HTMLElement, handlers: ProgramViewHandlers) {
    this.root = root;
    this.handlers = handlers;
  }

  /** Shows `program` with `exercise` in the editor. `editorLabel` describes the editor. */
  show(program: Segment[], exercise: string, language: string, editorLabel: string): void {
    this.rows = program.map((segment) =>
      segment.kind === "exercise" ? this.editorRow(exercise, language, editorLabel) : readOnlyRow(segment, language),
    );
    this.root.replaceChildren(...this.rows.map((row) => row.element));
    this.renumber();
  }

  /** The complete program. */
  get source(): string {
    return this.rows.map((row) => row.code()).join("");
  }

  /** The program with other code in the place of the tests. */
  sourceWith(ending: string): string {
    const rows = this.rows.filter((row) => row.kind !== "tests");
    return rows.map((row) => row.code()).join("") + ending;
  }

  /** The code in the editor. */
  get exercise(): string {
    return completeLines(this.editor?.value ?? "");
  }

  set exercise(code: string) {
    if (this.editor !== null) {
      this.editor.value = code.replace(/\n$/, "");
      this.updateColors();
      this.renumber();
    }
  }

  /** Marks those of the lines that are in the exercise, because error messages refer to them. */
  markErrors(lines: number[]): void {
    this.marks.forEach((mark) => mark.remove());
    this.marks = [];
    for (const line of lines) {
      const row = this.rowOf(line);
      if (row?.kind === "exercise") {
        this.marks.push(this.mark(row, line, "error"));
      }
    }
  }

  /** Shows a line to the user, also if it is in a folded part. */
  showLine(line: number): void {
    const row = this.rowOf(line);
    if (row === undefined) {
      return;
    }
    row.element.setAttribute("open", "");
    if (row.kind === "exercise" && this.editor !== null) {
      const before = this.editor.value.split("\n").slice(0, line - row.first);
      const start = before.reduce((sum, text) => sum + text.length + 1, 0);
      this.editor.focus({ preventScroll: true });
      this.editor.setSelectionRange(start, start);
    }
    this.root.querySelector(".line-mark.shown")?.remove();
    const mark = this.mark(row, line, "shown");
    this.marks.push(mark);
    mark.scrollIntoView({ block: "center", behavior: "smooth" });
  }

  /** Marks the line that a program has reached, or none. */
  markCurrent(line: number | null): void {
    this.current?.remove();
    this.current = null;
    const row = line === null ? undefined : this.rowOf(line);
    if (line !== null && row !== undefined) {
      this.current = this.mark(row, line, "current");
      this.current.scrollIntoView({ block: "nearest" });
    }
  }

  /** The numbers of the first and the last line of the exercise. */
  get exerciseLines(): [first: number, last: number] {
    const row = this.rows.find((other) => other.kind === "exercise");
    return row === undefined ? [0, 0] : [row.first, row.first + lineCount(row.code()) - 1];
  }

  private rowOf(line: number): Row | undefined {
    return this.rows.find((row) => line >= row.first && line < row.first + lineCount(row.code()));
  }

  private mark(row: Row, line: number, kind: "error" | "shown" | "current"): HTMLElement {
    const mark = create("div", "line-mark " + kind);
    mark.style.setProperty("--line", String(line - row.first));
    row.lines.append(mark);
    return mark;
  }

  private editorRow(exercise: string, language: string, label: string): Row {
    const editor = document.createElement("textarea");
    editor.id = "editor";
    editor.wrap = "off";
    editor.spellcheck = false;
    editor.autocapitalize = "off";
    editor.autocomplete = "off";
    editor.setAttribute("aria-label", label);
    editor.value = exercise.replace(/\n$/, "");
    editor.addEventListener("input", () => {
      this.markErrors([]);
      this.renumber();
      this.handlers.onEdit();
    });
    enhanceEditor(editor, language, () => this.handlers.onRun());
    const { element: area, update } = colorEditor(editor, language);
    this.editor = editor;
    this.updateColors = update;

    const gutter = createGutter();
    const element = document.createElement("div");
    element.className = "segment code exercise";
    element.append(gutter, area);
    return { kind: "exercise", element, gutter, lines: element, first: 1, range: null, code: () => this.exercise };
  }

  /** Updates the line numbers and the editor's height. */
  private renumber(): void {
    let first = 1;
    for (const row of this.rows) {
      const count = lineCount(row.code());
      row.first = first;
      row.gutter.textContent = lineNumbers(first, count);
      if (row.range !== null) {
        row.range.textContent = "lines " + first + "–" + (first + count - 1);
      }
      first += count;
    }
    if (this.editor !== null) {
      this.editor.rows = Math.max(MIN_EDITOR_LINES, lineCount(this.exercise));
    }
  }
}

function readOnlyRow(segment: Segment, language: string): Row {
  const gutter = createGutter();
  const text = document.createElement("pre");
  text.className = "source";
  text.append(...highlighted(segment.code, language));
  const code = document.createElement("div");
  code.className = "code";
  code.append(gutter, text);
  if (segment.label === "") {
    code.classList.add("segment");
    return { kind: segment.kind, element: code, gutter, lines: code, first: 1, range: null, code: () => segment.code };
  }

  const label = document.createElement("span");
  label.textContent = segment.label;
  const range = document.createElement("span");
  range.className = "range";
  const summary = document.createElement("summary");
  summary.append(label, range);
  const details = document.createElement("details");
  details.className = "segment " + segment.kind;
  details.open = !segment.collapsed;
  details.append(summary, code);
  return { kind: segment.kind, element: details, gutter, lines: code, first: 1, range, code: () => segment.code };
}

function createGutter(): HTMLElement {
  const gutter = document.createElement("pre");
  gutter.className = "gutter";
  gutter.setAttribute("aria-hidden", "true");
  return gutter;
}
