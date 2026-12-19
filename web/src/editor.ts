/** The code editor: a <textarea> on top of the same code in colors. */
import { create } from "./dom.js";
import { highlighted } from "./highlight.js";

const INDENT = "    ";

/** A change of the text: replaces the characters from `start` to `end`. */
export interface Change {
  start: number;
  end: number;
  text: string;
  /** What is selected afterwards. */
  selection: [start: number, end: number];
}

/**
 * Puts `textarea` on top of a copy of its text in colors, and returns the element
 * that contains both. The text of the textarea itself is invisible (see style.css).
 *
 * The returned `update` has to be called after the code was changed by a program.
 */
export function colorEditor(textarea: HTMLTextAreaElement, language: string): { element: HTMLElement; update(): void } {
  const text = create("code");
  const copy = create("pre", "editor-colors");
  copy.setAttribute("aria-hidden", "true");
  copy.append(text);
  const element = create("div", "editor-area");
  element.append(copy, textarea);

  const update = (): void => text.replaceChildren(...highlighted(textarea.value, language));
  textarea.addEventListener("input", update);
  textarea.addEventListener("scroll", () => {
    text.style.transform = "translateX(" + -textarea.scrollLeft + "px)";
  });
  update();
  return { element, update };
}

/**
 * Adds to `textarea`:
 *
 * - Tab inserts spaces or indents the selected lines, and Shift+Tab does the
 *   opposite (press Escape first to move the focus out with Tab);
 * - Enter keeps the indentation, and Backspace removes one level of it;
 * - Ctrl+/ turns lines into comments and back;
 * - Ctrl+Enter (Cmd+Enter on macOS) runs the code.
 */
export function enhanceEditor(textarea: HTMLTextAreaElement, language: string, onRun: () => void): void {
  const commentMark = { python: "#", sql: "--" }[language] ?? "//";
  let tabMovesFocus = false;
  textarea.addEventListener("keydown", (event) => {
    if (event.isComposing) {
      return;
    }
    if (event.key === "Escape") {
      tabMovesFocus = true;
      return;
    }
    const control = event.ctrlKey || event.metaKey;
    if (control && event.key === "Enter") {
      event.preventDefault();
      onRun();
      return;
    }
    const { value, selectionStart, selectionEnd } = textarea;
    let change: Change | null = null;
    if (control && event.key === "/") {
      change = changeLines(value, selectionStart, selectionEnd, (lines) => toggleComments(lines, commentMark));
    } else if (event.key === "Tab" && !tabMovesFocus && !control && !event.altKey) {
      if (event.shiftKey) {
        change = changeLines(value, selectionStart, selectionEnd, unindent);
      } else if (value.slice(selectionStart, selectionEnd).includes("\n")) {
        change = changeLines(value, selectionStart, selectionEnd, indent);
      } else {
        change = insertion(selectionStart, selectionEnd, INDENT);
      }
      event.preventDefault();
    } else if (!control && !event.altKey) {
      change = changeForKey(event.key, value, selectionStart, selectionEnd, event.shiftKey);
    }
    if (change !== null) {
      event.preventDefault();
      apply(textarea, change);
    }
    tabMovesFocus = false;
  });
}

/** What Enter, Backspace and a closing brace do beyond the usual. */
function changeForKey(key: string, value: string, start: number, end: number, shift: boolean): Change | null {
  const line = value.slice(value.lastIndexOf("\n", start - 1) + 1, start);
  if (key === "Enter" && !shift) {
    return insertion(start, end, "\n" + nextIndent(line));
  }
  if (key === "Backspace" && start === end) {
    const count = spacesToDelete(line);
    return count > 1 ? insertion(start - count, end, "") : null;
  }
  if (key === "}" && start === end && /^ +$/.test(line)) {
    return insertion(start - spacesToDelete(line), end, "}");
  }
  return null;
}

/** The indentation of a new line that follows `line`. */
export function nextIndent(line: string): string {
  const indentation = /^ */.exec(line)?.[0] ?? "";
  return /[:{([]\s*$/.test(line) ? indentation + INDENT : indentation;
}

/** How many characters Backspace deletes at the end of `line`: one level of indentation, or 1. */
export function spacesToDelete(line: string): number {
  return /^ +$/.test(line) ? ((line.length - 1) % INDENT.length) + 1 : 1;
}

export function indent(lines: string[]): string[] {
  return lines.map((line) => (line === "" ? "" : INDENT + line));
}

export function unindent(lines: string[]): string[] {
  return lines.map((line) => line.replace(/^ {1,4}/, ""));
}

/** Turns the lines into comments, or back into code if all of them are comments. */
export function toggleComments(lines: string[], mark: string): string[] {
  const used = lines.filter((line) => line.trim() !== "");
  if (used.every((line) => line.trimStart().startsWith(mark))) {
    return lines.map((line) => {
      const start = line.indexOf(mark);
      const rest = line.slice(start + mark.length);
      return start < 0 ? line : line.slice(0, start) + rest.replace(/^ /, "");
    });
  }
  const column = Math.min(...used.map((line) => line.length - line.trimStart().length));
  return lines.map((line) => (line.trim() === "" ? line : line.slice(0, column) + mark + " " + line.slice(column)));
}

/** Changes all lines that are touched by the selection, and keeps them selected. */
export function changeLines(
  value: string,
  selectionStart: number,
  selectionEnd: number,
  action: (lines: string[]) => string[],
): Change {
  const start = value.lastIndexOf("\n", selectionStart - 1) + 1;
  // A selection of complete lines ends at the start of the line after them.
  const last = selectionEnd > selectionStart && value[selectionEnd - 1] === "\n" ? selectionEnd - 1 : selectionEnd;
  const lineEnd = value.indexOf("\n", last);
  const end = lineEnd < 0 ? value.length : lineEnd;
  const before = value.slice(start, end);
  const text = action(before.split("\n")).join("\n");
  if (selectionStart === selectionEnd) {
    const cursor = Math.max(start, selectionStart + text.length - before.length);
    return { start, end, text, selection: [cursor, cursor] };
  }
  return { start, end, text, selection: [start, start + text.length] };
}

function insertion(start: number, end: number, text: string): Change {
  return { start, end, text, selection: [start + text.length, start + text.length] };
}

function apply(textarea: HTMLTextAreaElement, { start, end, text, selection }: Change): void {
  if (textarea.value.slice(start, end) !== text) {
    textarea.setSelectionRange(start, end);
    // execCommand keeps the browser's undo history working; fall back if unsupported.
    const done = text === "" ? document.execCommand("delete") : document.execCommand("insertText", false, text);
    if (!done) {
      textarea.setRangeText(text, start, end, "end");
      textarea.dispatchEvent(new Event("input"));
    }
  }
  textarea.setSelectionRange(...selection);
}
