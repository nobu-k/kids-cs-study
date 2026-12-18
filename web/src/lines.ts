/** Helpers for code made of complete lines, i.e. lines that end with a line break. */

/** Adds the line break that `text` lacks at its end, if any. */
export function completeLines(text: string): string {
  return text.endsWith("\n") ? text : text + "\n";
}

/** The number of lines in `text`, which consists of complete lines. */
export function lineCount(text: string): number {
  return text.split("\n").length - 1;
}

/** The numbers of `count` lines starting with `first`, one per line. */
export function lineNumbers(first: number, count: number): string {
  return Array.from({ length: count }, (_, index) => first + index).join("\n");
}
