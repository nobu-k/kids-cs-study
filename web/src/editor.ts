/** Small conveniences for the plain <textarea> code editor. */

const INDENT = "    ";

/**
 * Adds to `textarea`:
 *
 * - Tab inserts spaces (press Escape first to move the focus out with Tab);
 * - Enter keeps the indentation, and Backspace removes one level of it;
 * - Ctrl+Enter (Cmd+Enter on macOS) runs the code.
 */
export function enhanceEditor(textarea: HTMLTextAreaElement, onRun: () => void): void {
  let tabMovesFocus = false;
  textarea.addEventListener("keydown", (event) => {
    if (event.isComposing) {
      return;
    }
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      onRun();
      return;
    }
    if (event.key === "Escape") {
      tabMovesFocus = true;
      return;
    }
    const plain = !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey;
    if (plain && event.key === "Tab" && !tabMovesFocus) {
      event.preventDefault();
      insertText(textarea, INDENT);
    } else if (plain && event.key === "Enter") {
      event.preventDefault();
      insertText(textarea, "\n" + nextIndent(lineBeforeCursor(textarea)));
    } else if (plain && event.key === "Backspace" && textarea.selectionStart === textarea.selectionEnd) {
      const count = spacesToDelete(lineBeforeCursor(textarea));
      if (count > 1) {
        event.preventDefault();
        textarea.setSelectionRange(textarea.selectionStart - count, textarea.selectionStart);
        insertText(textarea, "");
      }
    }
    tabMovesFocus = false;
  });
}

/** The indentation of a new line that follows `line`. */
export function nextIndent(line: string): string {
  const indent = /^ */.exec(line)?.[0] ?? "";
  return /[:{([]\s*$/.test(line) ? indent + INDENT : indent;
}

/** How many characters Backspace deletes at the end of `line`: one level of indentation, or 1. */
export function spacesToDelete(line: string): number {
  return /^ +$/.test(line) ? ((line.length - 1) % INDENT.length) + 1 : 1;
}

/** The text between the start of the current line and the cursor. */
function lineBeforeCursor(textarea: HTMLTextAreaElement): string {
  const before = textarea.value.slice(0, textarea.selectionStart);
  return before.slice(before.lastIndexOf("\n") + 1);
}

/** Replaces the selection with `text`. */
function insertText(textarea: HTMLTextAreaElement, text: string): void {
  // execCommand keeps the browser's undo history working; fall back if unsupported.
  const done = text === "" ? document.execCommand("delete") : document.execCommand("insertText", false, text);
  if (!done) {
    textarea.setRangeText(text, textarea.selectionStart, textarea.selectionEnd, "end");
    textarea.dispatchEvent(new Event("input"));
  }
}
