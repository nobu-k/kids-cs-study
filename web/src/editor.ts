/** Small conveniences for the plain <textarea> code editor. */

const INDENT = "    ";

/**
 * Tab inserts spaces and Ctrl+Enter (Cmd+Enter on macOS) runs the code. Press
 * Escape first to move the focus out of the editor with Tab.
 */
export function enhanceEditor(textarea: HTMLTextAreaElement, onRun: () => void): void {
  let tabMovesFocus = false;
  textarea.addEventListener("keydown", (event) => {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      onRun();
      return;
    }
    if (event.key === "Escape") {
      tabMovesFocus = true;
      return;
    }
    if (event.key === "Tab" && !tabMovesFocus && !event.shiftKey && !event.altKey && !event.ctrlKey && !event.metaKey) {
      event.preventDefault();
      insertText(textarea, INDENT);
    }
    tabMovesFocus = false;
  });
}

function insertText(textarea: HTMLTextAreaElement, text: string): void {
  // execCommand keeps the browser's undo history working; fall back if unsupported.
  if (!document.execCommand("insertText", false, text)) {
    textarea.setRangeText(text, textarea.selectionStart, textarea.selectionEnd, "end");
    textarea.dispatchEvent(new Event("input"));
  }
}
