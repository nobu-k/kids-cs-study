/**
 * Shows the value that a test expected next to the one it got, with the
 * differences marked. Lists are rows of cells, trees are pictures.
 */
import { binaryTree, type BinaryNode } from "./animation/layout.js";
import { Picture } from "./animation/picture.js";
import type { State } from "./animation/scene.js";
import { create } from "./dom.js";
import { parseList, parseTable, parseTree, treeSize, type TreeValue } from "./values.js";

/** A list with more elements is shown around the first difference only. */
const MAX_ELEMENTS = 16;
/** How many equal elements to show before the first difference. */
const ELEMENTS_BEFORE = 3;
/** Lists whose texts are longer than this are shown as columns instead of rows. */
const MAX_ROW_CHARACTERS = 72;
/** The greatest tree that is shown as a picture. */
const MAX_NODES = 31;
/** A longer text is shown around the first difference only. */
const MAX_CHARACTERS = 300;

export function comparison(expected: string, got: string): HTMLElement {
  const element = create("div", "comparison");
  const add = (view: HTMLElement, isComplete: boolean): HTMLElement => {
    element.append(view);
    if (!isComplete) {
      element.append(completeValues(expected, got));
    }
    return element;
  };

  const [expectedTree, gotTree] = [parseTree(expected), parseTree(got)];
  if (expectedTree !== undefined && gotTree !== undefined) {
    const sizes = [treeSize(expectedTree), treeSize(gotTree)];
    if (Math.max(...sizes) > 1 && Math.max(...sizes) <= MAX_NODES) {
      return add(compareTrees(expectedTree, gotTree), true);
    }
  }
  const [expectedTable, gotTable] = [parseTable(expected), parseTable(got)];
  if (expectedTable !== null && gotTable !== null && haveSameShortCells(expectedTable, gotTable)) {
    return add(compareTables(expectedTable, gotTable), true);
  }
  const [expectedList, gotList] = [parseList(expected), parseList(got)];
  if (expectedList !== null && gotList !== null && expectedList.length + gotList.length > 0) {
    return add(...compareLists(expectedList, gotList));
  }
  return add(...compareTexts(expected, got));
}

function completeValues(expected: string, got: string): HTMLElement {
  const details = create("details");
  const summary = create("summary", "", "Show the complete values");
  details.append(summary, create("pre", "", "expected " + expected + "\ngot      " + got));
  return details;
}

function compareLists(expected: string[], got: string[]): [HTMLElement, boolean] {
  const length = Math.max(expected.length, got.length);
  let first = 0;
  while (first < length && expected[first] === got[first]) {
    first += 1;
  }
  const isComplete = length <= MAX_ELEMENTS;
  const start = isComplete ? 0 : Math.max(0, Math.min(first - ELEMENTS_BEFORE, length - MAX_ELEMENTS));
  const end = Math.min(length, start + MAX_ELEMENTS);
  const indices = Array.from({ length: end - start }, (_, i) => start + i);

  const positions: HTMLElement[] = indices.map((index) => heading(String(index), "col"));
  const cells = (list: string[], other: string[], isGot: boolean): HTMLElement[] =>
    indices.map((index) => {
      const text = list[index];
      const className = text === undefined ? "missing" : isGot && text !== other[index] ? "wrong" : "";
      const cell = create("td", className, text ?? "");
      if (text === undefined) {
        cell.title = "nothing";
      }
      return cell;
    });
  const rows = [
    [heading("", "col"), ...positions],
    [heading("expected", "row"), ...cells(expected, got, false)],
    [heading("got", "row"), ...cells(got, expected, true)],
  ];
  if (start > 0) {
    rows.forEach((row) => row.splice(1, 0, create("td", "more", "…")));
  }
  if (end < length) {
    rows.forEach((row) => row.push(create("td", "more", "…")));
  }
  const characters = (list: string[]): number =>
    indices.reduce((sum, index) => sum + Math.max(3, (list[index] ?? "").length) + 1, 0);
  const isWide = Math.max(characters(expected), characters(got)) > MAX_ROW_CHARACTERS;
  return [tableOf(isWide ? transpose(rows) : rows, "list"), isComplete];
}

function heading(text: string, scope: "row" | "col"): HTMLElement {
  const cell = create("th", "", text);
  cell.scope = scope;
  return cell;
}

function transpose<T>(rows: T[][]): T[][] {
  return (rows[0] as T[]).map((_, column) => rows.map((row) => row[column] as T));
}

function tableOf(rows: HTMLElement[][], className: string): HTMLElement {
  const table = create("table", className);
  for (const cells of rows) {
    const row = create("tr");
    row.append(...cells);
    table.append(row);
  }
  const scroll = create("div", "scroll");
  scroll.append(table);
  return scroll;
}

function haveSameShortCells(expected: string[][], got: string[][]): boolean {
  return (
    expected.length === got.length &&
    expected[0]?.length === got[0]?.length &&
    expected.length <= 12 &&
    [...expected, ...got].every((row) => row.length <= 12 && row.every((text) => text.length <= 5))
  );
}

function compareTables(expected: string[][], got: string[][]): HTMLElement {
  const grid = (rows: string[][], others: string[][] | null): HTMLElement =>
    tableOf(
      rows.map((row, r) =>
        row.map((text, c) => create("td", others !== null && text !== others[r]?.[c] ? "wrong" : "", withoutQuotes(text))),
      ),
      "grid",
    );
  return sideBySide(grid(expected, null), grid(got, expected));
}

/** A single character is easier to read without quotes. */
function withoutQuotes(text: string): string {
  return /^(["']).\1$/.test(text) ? text.slice(1, -1) : text;
}

function sideBySide(expected: HTMLElement, got: HTMLElement): HTMLElement {
  const element = create("div", "side-by-side");
  for (const [name, view] of [
    ["expected", expected],
    ["got", got],
  ] as const) {
    const figure = create("figure");
    figure.append(create("figcaption", "", name), view);
    element.append(figure);
  }
  return element;
}

function compareTrees(expected: TreeValue | null, got: TreeValue | null): HTMLElement {
  return sideBySide(treePicture("expected", expected, null), treePicture("got", got, expected));
}

/** Draws `tree`. Nodes that are not at the same place in `other` are marked. */
function treePicture(name: string, tree: TreeValue | null, other: TreeValue | null): HTMLElement {
  if (tree === null) {
    return create("p", "", "an empty tree");
  }
  const states: Record<string, State> = {};
  const nodeOf = (node: TreeValue | null, twin: TreeValue | null, id: string): BinaryNode | null => {
    if (node === null) {
      return null;
    }
    if (name === "got" && node.text !== twin?.text) {
      states[id] = "wrong";
    }
    return {
      id,
      text: node.text,
      left: nodeOf(node.left, twin?.left ?? null, id + "l"),
      right: nodeOf(node.right, twin?.right ?? null, id + "r"),
    };
  };
  const picture = new Picture();
  const frame = { caption: "the tree that the test " + name, ...binaryTree(nodeOf(tree, other, "n"), { states }) };
  picture.prepare([frame]);
  picture.show(frame);
  const element = create("div", "scroll");
  element.append(picture.element);
  return element;
}

function compareTexts(expected: string, got: string): [HTMLElement, boolean] {
  let start = 0;
  while (start < expected.length && start < got.length && expected[start] === got[start]) {
    start += 1;
  }
  let end = 0;
  while (end < Math.min(expected.length, got.length) - start && expected.at(-1 - end) === got.at(-1 - end)) {
    end += 1;
  }
  // Short values are easier to compare as a whole.
  if (start + end < 4) {
    start = end = 0;
  }
  const isComplete = Math.max(expected.length, got.length) <= MAX_CHARACTERS;
  const value = (text: string, className: string): Node[] => {
    let before = text.slice(0, start);
    let difference = text.slice(start, text.length - end);
    let after = text.slice(text.length - end);
    if (!isComplete) {
      before = before.length > 60 ? "…" + before.slice(-50) : before;
      difference = difference.length > 200 ? difference.slice(0, 200) + "…" : difference;
      after = after.length > 60 ? after.slice(0, 50) + "…" : after;
    }
    return [document.createTextNode(before), create("mark", className, difference), document.createTextNode(after)];
  };
  const element = create("div", "texts");
  const row = (name: string, text: string, className: string): void => {
    const line = create("span", "value");
    line.append(...value(text, className));
    element.append(create("span", "name", name), line);
  };
  row("expected", expected, "");
  row("got", got, "wrong");
  return [element, isComplete];
}
