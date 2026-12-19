/** Places the shapes of common structures: arrays, trees, graphs, tables. */
import { BOX_SIZE, widthOf, type Link, type Shape, type State } from "./scene.js";

/** An element that keeps its identity when it moves. */
export interface Item {
  id: string;
  text: string;
}

/** Gives each value an identity. */
export function itemsOf(values: ReadonlyArray<number | string>, prefix = "item"): Item[] {
  return values.map((value, index) => ({ id: prefix + index, text: String(value) }));
}

export interface RowOptions {
  x?: number;
  y?: number;
  /** Distinguishes the slots of several rows. */
  name?: string;
  /** The states of the elements, by position. */
  states?: Record<number, State | undefined>;
  /** Texts below the slots; by default the positions. */
  notes?: ((index: number) => string) | null;
  /** Whether to draw the empty slots. */
  slots?: boolean;
}

export const SLOT = BOX_SIZE + 4;

/** The center of a slot in a row. */
export function slotX(index: number, x = 0): number {
  return x + index * SLOT;
}

/** An array: slots side by side, and the elements in them. `null` is an empty slot. */
export function row(items: ReadonlyArray<Item | null>, options: RowOptions = {}): Shape[] {
  const { x = 0, y = 0, name = "slot", states = {}, notes = String, slots = true } = options;
  const shapes: Shape[] = [];
  if (slots) {
    items.forEach((_, index) => {
      shapes.push({
        id: name + index,
        kind: "slot",
        x: slotX(index, x),
        y,
        text: "",
        note: notes === null ? undefined : notes(index),
      });
    });
  }
  items.forEach((item, index) => {
    if (item !== null) {
      shapes.push({ id: item.id, kind: "box", x: slotX(index, x), y, text: item.text, width: 36, height: 36, state: states[index] });
    }
  });
  return shapes;
}

/**
 * A name with an arrow that points up to a slot of a row. If two of them point to the
 * same slot, put one of them into the next `line`.
 */
export function pointer(name: string, index: number, options: { x?: number; y?: number; line?: number } = {}): Shape {
  const { x = 0, y = 0, line = 0 } = options;
  return { id: "pointer-" + name, kind: "text", x: slotX(index, x), y: y + 46 + 34 * line, text: "↑", note: name };
}

/** Elements on top of each other. The last one is on top, and `y` is the place of the first one. */
export function pile(
  items: ReadonlyArray<Item>,
  options: { x?: number; y?: number; name?: string; states?: Record<number, State | undefined>; width?: number } = {},
): Shape[] {
  const { x = 0, y = 0, name = "stack", states = {}, width = 48 } = options;
  return [
    { id: name + "-name", kind: "text", x, y: y + 34, text: name },
    ...items.map((item, index): Shape => ({
      id: item.id,
      kind: "box",
      x,
      y: y - index * 34,
      text: item.text,
      width,
      height: 30,
      state: states[index],
    })),
  ];
}

/** Slots in a circle, clockwise, with slot 0 at the top. `null` is an empty slot. */
export function ring(
  items: ReadonlyArray<Item | null>,
  options: { radius?: number; states?: Record<number, State | undefined> } = {},
): Shape[] {
  const { radius = 100, states = {} } = options;
  const places = items.map((_, index) => ringPlace(index, items.length, radius));
  return [
    ...places.map(([x, y], index): Shape => ({ id: "slot" + index, kind: "slot", x, y, text: "", note: String(index) })),
    ...items.flatMap((item, index): Shape[] => {
      const [x, y] = places[index] as [number, number];
      return item === null ? [] : [{ id: item.id, kind: "box", x, y, text: item.text, width: 36, height: 36, state: states[index] }];
    }),
  ];
}

/** The place of a slot in a ring with `count` slots. */
export function ringPlace(index: number, count: number, radius: number): [x: number, y: number] {
  const angle = (2 * Math.PI * index) / count;
  return [Math.round(radius * Math.sin(angle)), Math.round(-radius * Math.cos(angle))];
}

/** A text that is not part of a structure. */
export function label(id: string, text: string, x: number, y: number): Shape {
  return { id, kind: "text", x, y, text };
}

/** The name of a row whose slots begin at `left`. It ends before them. */
export function rowLabel(id: string, text: string, left: number, y: number): Shape {
  const shape = label(id, text, left, y);
  return { ...shape, x: left - widthOf(shape) / 2 - 4 };
}

/** A node of a binary tree. */
export interface BinaryNode extends Item {
  left: BinaryNode | null;
  right: BinaryNode | null;
  note?: string | undefined;
}

export interface TreeOptions {
  x?: number;
  y?: number;
  states?: Record<string, State | undefined>;
  linkStates?: Record<string, State | undefined>;
  columnWidth?: number;
}

/**
 * A binary tree. Each node has its own column, in the order from the left to the
 * right. The link to a node has the id "to-" + the id of the node.
 */
export function binaryTree(root: BinaryNode | null, options: TreeOptions = {}): { shapes: Shape[]; links: Link[] } {
  const { x = 0, y = 0, states = {}, linkStates = {}, columnWidth = 42 } = options;
  const shapes: Shape[] = [];
  const links: Link[] = [];
  let column = 0;
  const visit = (node: BinaryNode | null, depth: number, parent: BinaryNode | null): void => {
    if (node === null) {
      return;
    }
    if (parent !== null) {
      links.push({ id: "to-" + node.id, from: parent.id, to: node.id, state: linkStates[node.id] });
    }
    visit(node.left, depth + 1, node);
    shapes.push({
      id: node.id,
      kind: "circle",
      x: x + column * columnWidth,
      y: y + depth * 62,
      text: node.text,
      state: states[node.id],
      note: node.note,
    });
    column += 1;
    visit(node.right, depth + 1, node);
  };
  visit(root, 0, null);
  return { shapes, links };
}

/** A node of a tree with any number of children. */
export interface TreeNode extends Item {
  children: TreeNode[];
  note?: string | undefined;
  /** A text at the link to the parent. */
  edge?: string | undefined;
  width?: number;
  kind?: "box" | "circle";
}

/** A tree with any number of children. Each leaf has its own column. */
export function tree(root: TreeNode, options: TreeOptions = {}): { shapes: Shape[]; links: Link[] } {
  const { x = 0, y = 0, states = {}, linkStates = {}, columnWidth = 46 } = options;
  const shapes: Shape[] = [];
  const links: Link[] = [];
  let column = 0;
  const visit = (node: TreeNode, depth: number): number => {
    const places = node.children.map((child) => {
      links.push({ id: "to-" + child.id, from: node.id, to: child.id, text: child.edge, state: linkStates[child.id] });
      return visit(child, depth + 1);
    });
    let place = x + column * columnWidth;
    if (places.length === 0) {
      column += 1;
    } else {
      place = ((places[0] as number) + (places[places.length - 1] as number)) / 2;
    }
    shapes.push({
      id: node.id,
      kind: node.kind ?? "circle",
      x: place,
      y: y + depth * 66,
      text: node.text,
      width: node.width ?? 36,
      height: 36,
      state: states[node.id],
      note: node.note,
      // Below the root, the links would cross the text.
      noteAbove: depth === 0,
    });
    return place;
  };
  visit(root, 0);
  return { shapes, links };
}

export interface GraphEdge {
  from: number;
  to: number;
  weight?: number;
}

/** A graph whose nodes are at fixed places. The edges have the ids "from-to". */
export function graph(
  places: ReadonlyArray<readonly [x: number, y: number]>,
  edges: ReadonlyArray<GraphEdge>,
  options: {
    directed?: boolean;
    names?: ReadonlyArray<string>;
    states?: Record<number, State | undefined>;
    linkStates?: Record<string, State | undefined>;
    notes?: ReadonlyArray<string | undefined>;
  } = {},
): { shapes: Shape[]; links: Link[] } {
  const { directed = false, names, states = {}, linkStates = {}, notes } = options;
  /** Whether an edge leaves the node steeply downwards (1) or upwards (-1). */
  const hasSteepEdge = (node: number, direction: 1 | -1): boolean =>
    edges.some(({ from, to }) => {
      const other = places[from === node ? to : to === node ? from : -1];
      const place = places[node];
      return other !== undefined && place !== undefined && (other[1] - place[1]) * direction > 0.7 * Math.abs(other[0] - place[0]);
    });
  return {
    shapes: places.map(([x, y], index) => ({
      id: "node" + index,
      kind: "circle",
      x,
      y,
      text: names?.[index] ?? String(index),
      state: states[index],
      note: notes?.[index],
      noteAbove: hasSteepEdge(index, 1) && !hasSteepEdge(index, -1),
    })),
    links: edges.map(({ from, to, weight }) => ({
      id: from + "-" + to,
      from: "node" + from,
      to: "node" + to,
      arrow: directed,
      text: weight === undefined ? undefined : String(weight),
      state: linkStates[from + "-" + to],
    })),
  };
}

/** A table with a name for each row and each column. The cells have the ids "cell<row>-<column>". */
export function table(
  cells: ReadonlyArray<ReadonlyArray<string>>,
  options: {
    x?: number;
    y?: number;
    rows?: ReadonlyArray<string>;
    columns?: ReadonlyArray<string>;
    states?: Record<string, State | undefined>;
    cellSize?: number;
    name?: string;
  } = {},
): Shape[] {
  const { x = 0, y = 0, rows = [], columns = [], states = {}, cellSize = 36, name = "cell" } = options;
  const shapes: Shape[] = [];
  columns.forEach((text, column) => {
    shapes.push({ id: name + "-column" + column, kind: "text", x: x + column * cellSize, y: y - cellSize, text });
  });
  cells.forEach((line, r) => {
    const title = rows[r];
    if (title !== undefined) {
      shapes.push(rowLabel(name + "-row" + r, title, x - cellSize / 2, y + r * cellSize));
    }
    line.forEach((text, c) => {
      shapes.push({
        id: name + r + "-" + c,
        kind: "box",
        x: x + c * cellSize,
        y: y + r * cellSize,
        text,
        width: cellSize - 2,
        height: cellSize - 2,
        state: states[r + "-" + c],
      });
    });
  });
  return shapes;
}
