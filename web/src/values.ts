/**
 * Reads values as programs print them (Python's repr and Rust's {:?}), to show
 * them as pictures. The texts of elements stay as they are.
 */

/** A node of a binary tree, which the tests write as `value(left, right)`, with "-" for no node. */
export interface TreeValue {
  text: string;
  left: TreeValue | null;
  right: TreeValue | null;
}

/** Splits the text between brackets at its commas, except for those in inner brackets and strings. */
function splitElements(text: string): string[] | null {
  const elements: string[] = [];
  const open: string[] = [];
  let start = 0;
  for (let i = 0; i < text.length; i += 1) {
    const character = text[i] as string;
    if (character === '"' || character === "'") {
      const end = endOfString(text, i);
      if (end < 0) {
        return null;
      }
      i = end;
    } else if ("([{".includes(character)) {
      open.push(character);
    } else if (")]}".includes(character)) {
      if (open.pop() !== "([{"[")]}".indexOf(character)]) {
        return null;
      }
    } else if (character === "," && open.length === 0) {
      elements.push(text.slice(start, i).trim());
      start = i + 1;
    }
  }
  const last = text.slice(start).trim();
  if (last !== "") {
    elements.push(last);
  }
  return open.length === 0 ? elements : null;
}

/** The position of the quote that ends the string which begins at `start`, or -1. */
function endOfString(text: string, start: number): number {
  for (let i = start + 1; i < text.length; i += 1) {
    if (text[i] === "\\") {
      i += 1;
    } else if (text[i] === text[start]) {
      return i;
    }
  }
  return -1;
}

/** The elements of a list such as `[7, None]`, or null if `text` is something else. */
export function parseList(text: string): string[] | null {
  return text.startsWith("[") && text.endsWith("]") ? splitElements(text.slice(1, -1)) : null;
}

/** The rows of a table: a list of at least two lists of the same length. */
export function parseTable(text: string): string[][] | null {
  const rows = parseList(text)?.map(parseList) ?? [];
  const columns = rows[0]?.length ?? 0;
  const isTable = rows.length > 1 && columns > 1 && rows.every((row) => row?.length === columns);
  return isTable ? (rows as string[][]) : null;
}

/** Reads a tree such as `'5(2, 8)'`. The result is undefined if `text` is something else. */
export function parseTree(text: string): TreeValue | null | undefined {
  const tree = /^(["'])(.*)\1$/.exec(text)?.[2];
  return tree === undefined ? undefined : parseNode(tree);
}

function parseNode(text: string): TreeValue | null | undefined {
  if (text === "-") {
    return null;
  }
  const match = /^([\w.-]+)(?:\((.*)\))?$/.exec(text);
  if (match === null) {
    return undefined;
  }
  const value = match[1] as string;
  if (match[2] === undefined) {
    return { text: value, left: null, right: null };
  }
  const sides = splitElements(match[2])?.map(parseNode) ?? [];
  const [left, right] = sides;
  return sides.length === 2 && left !== undefined && right !== undefined ? { text: value, left, right } : undefined;
}

export function treeSize(tree: TreeValue | null): number {
  return tree === null ? 0 : 1 + treeSize(tree.left) + treeSize(tree.right);
}
