/**
 * Draws the objects of a step: lists and dictionaries as rows of cells, and objects
 * that refer to each other as a chain, a ring or a tree.
 */
import { ringPlace, rowLabel } from "../animation/layout.js";
import type { Frame, Link, Shape, State } from "../animation/scene.js";
import { bounds } from "../animation/scene.js";
import type { HeapObject, Step, Value } from "./trace.js";

/** Fields that lead back. They do not determine the places of the objects. */
const BACK_FIELDS = new Set(["previous", "prev", "parent"]);
/** Objects with such a field belong to a chain or a tree, even if the field is None. */
const LINK_FIELDS = new Set(["next", "left", "right", "children", ...BACK_FIELDS]);

/** Rows of cells are at most this wide. */
const MAX_WIDTH = 760;
const CELL_HEIGHT = 36;
/** The height of an arrow and the name below it. */
const GAP = 34;
/** The height of the cells of a table. */
const ROW_HEIGHT = 30;
/** Longer lists, tables and chains are shown only partly. */
const MAX_CELLS = 24;
const MAX_ROWS = 16;
/** The width of the cells in a table with many columns. */
const PICTURE_CELL = 20;
const MAX_CHAIN = 10;
const MAX_NODES = 31;

interface Drawing {
  shapes: Shape[];
  links: Link[];
}

/** A reference from one object to another. */
interface Reference {
  field: string;
  to: number;
  /** The key, if the field is a dictionary. */
  label?: string;
}

/** Draws the objects of `step`. What has changed since the step before is marked. */
export function drawStep(step: Step, before: Step | null): Frame {
  return new StepDrawing(step, before).draw();
}

class StepDrawing {
  private readonly step: Step;
  private readonly before: Step | null;
  /** The names of the variables and fields that refer to each object. */
  private readonly names = new Map<number, string[]>();

  constructor(step: Step, before: Step | null) {
    this.step = step;
    this.before = before;
    for (const [name, value] of step.variables) {
      const object = this.objectOf(value);
      if (object !== undefined && isContainer(object)) {
        for (const [field, inner] of object.fields ?? []) {
          this.addName(inner, name + "." + field);
        }
      } else if (typeof value === "number") {
        this.addName(value, name);
      }
    }
  }

  private addName(value: Value, name: string): void {
    if (typeof value === "number") {
      this.names.set(value, [...(this.names.get(value) ?? []), name]);
    }
  }

  private objectOf(value: Value): HeapObject | undefined {
    return typeof value === "number" ? this.step.heap[value] : undefined;
  }

  draw(): Frame {
    const parts: Drawing[] = [];
    for (const [number, names] of this.names) {
      const object = this.step.heap[number];
      if (object !== undefined && object.kind !== "object") {
        parts.push(this.drawCollection(number, object, names.join(", ")));
      }
    }
    for (const [number, object] of Object.entries(this.step.heap)) {
      if (object.kind === "text") {
        parts.push(this.drawCells(Number(number), object, object.text));
      }
    }
    parts.push(this.drawObjects());

    // Below each other.
    const frame: Frame = { caption: "", shapes: [], links: [] };
    let y = 0;
    for (const { shapes, links } of parts) {
      if (shapes.length === 0) {
        continue;
      }
      const box = bounds([{ caption: "", shapes, links }]);
      const shift = y - box.y;
      frame.shapes.push(...shapes.map((shape) => ({ ...shape, y: shape.y + shift })));
      frame.links.push(...links);
      y += box.height + 6;
    }
    return frame;
  }

  // Lists and dictionaries

  private drawCollection(number: number, object: HeapObject, name: string): Drawing {
    const rows = (object.items ?? []).map((item) => this.objectOf(item));
    if (rows.length > 0 && rows.every((row) => row?.kind === "list")) {
      return this.drawRows(number, object, name);
    }
    return this.drawCells(number, object, name);
  }

  /** The texts of the cells, and below them the positions or keys. */
  private cellsOf(object: HeapObject): { text: string; note: string | undefined }[] {
    if (object.entries !== undefined) {
      return object.entries.map(([key, value]) => ({ text: this.textOf(value), note: key }));
    }
    const isSet = object.kind === "set";
    return (object.items ?? []).map((value, index) => ({ text: this.textOf(value), note: isSet ? undefined : String(index) }));
  }

  private textOf(value: Value): string {
    const object = this.objectOf(value);
    if (object === undefined) {
      return String(value) === "None" ? "" : String(value);
    }
    // The name of the class is not important: Entry('cat', 7) -> 'cat', 7
    return /^\w+\((.+)\)$/.exec(object.text)?.[1] ?? object.text;
  }

  /** Whether the cell at `index` has another value than before. */
  private hasChanged(number: number, index: number): boolean {
    const now = this.step.heap[number];
    const then = this.before?.heap[number];
    if (this.before === null || now === undefined || now.kind === "text") {
      return false;
    }
    const at = (object: HeapObject | undefined): string | undefined => {
      const value = object?.entries?.[index]?.[1] ?? object?.items?.[index];
      return value === undefined ? undefined : typeof value === "number" ? "#" + value : value;
    };
    return then === undefined ? false : at(now) !== at(then);
  }

  /** One row of cells, in several lines if it is long, with arrows to the positions in use. */
  private drawCells(number: number, object: HeapObject, name: string): Drawing {
    const cells = this.cellsOf(object).slice(0, MAX_CELLS);
    const id = "object" + number;
    const width = cellWidth(cells.flatMap(({ text, note }) => [text, note ?? ""]));
    const perLine = Math.max(1, Math.floor(MAX_WIDTH / width));
    const shapes: Shape[] = [rowLabel(id + "-name", name, -width / 2, 0)];
    if (cells.length === 0) {
      shapes.push({ id: id + "-empty", kind: "text", x: 12, y: 0, text: "(empty)" });
    }

    const pointers = this.pointersTo(number);
    const place = (index: number): [x: number, line: number] => [(index % perLine) * width, Math.floor(index / perLine)];
    const lineY: number[] = [];
    let y = 0;
    for (let line = 0; line <= Math.floor(Math.max(0, cells.length - 1) / perLine); line += 1) {
      lineY.push(y);
      const here = [...pointers].filter(([index]) => place(index)[1] === line);
      y += CELL_HEIGHT + 22 + this.drawPointers(id, here, (index) => place(index)[0], y, shapes) * GAP;
    }
    cells.forEach(({ text, note }, index) => {
      const [x, line] = place(index);
      shapes.push({
        id: id + "-" + index,
        kind: "box",
        x,
        y: lineY[line] as number,
        text,
        width: width - 4,
        height: CELL_HEIGHT,
        note,
        state: this.hasChanged(number, index) ? "focus" : pointers.has(index) ? "compare" : undefined,
      });
    });
    const hidden = (object.length ?? 0) - cells.length;
    if (hidden > 0) {
      shapes.push({ id: id + "-more", kind: "text", x: 40, y, text: "and " + hidden + " more" });
    }
    return { shapes, links: [] };
  }

  /** The names of the positions in a list, by position. Position -1 and the one after the end are included. */
  private pointersTo(number: number): Map<number, string[]> {
    const length = this.step.heap[number]?.length ?? 0;
    const pointers = new Map<number, string[]>();
    for (const [list, index, text] of this.step.indices) {
      if (list === number && index >= -1 && index <= length) {
        pointers.set(index, [...(pointers.get(index) ?? []), text]);
      }
    }
    return pointers;
  }

  /** Draws arrows below a line of cells. Returns in how many lines, so that no names overlap. */
  private drawPointers(
    id: string,
    pointers: [index: number, names: string[]][],
    xOf: (index: number) => number,
    y: number,
    shapes: Shape[],
  ): number {
    const ends: number[] = [];
    for (const [index, names] of pointers.sort(([a], [b]) => a - b)) {
      const text = names.join(", ");
      const half = (text.length * 6.8) / 2;
      const x = index === -1 ? xOf(0) - (xOf(1) - xOf(0) || 44) : xOf(index);
      let line = ends.findIndex((end) => end < x - half);
      line = line < 0 ? ends.length : line;
      ends[line] = x + half + 6;
      shapes.push({ id: id + "-pointer" + index, kind: "text", x, y: y + 46 + line * GAP, text: "↑", note: text });
    }
    return ends.length;
  }

  /** A list of lists: one row for each of them. */
  private drawRows(number: number, object: HeapObject, name: string): Drawing {
    const rows = ((object.items ?? []) as number[]).slice(0, MAX_ROWS);
    const all = rows.flatMap((row) => this.cellsOf(this.step.heap[row] as HeapObject).map(({ text }) => text));
    // A picture has many columns of single characters. Small cells without quotes are enough.
    const isPicture = all.length > rows.length * MAX_CELLS && all.every((text) => /^('.'|.?)$/.test(text));
    const width = isPicture ? PICTURE_CELL : cellWidth(all);
    const id = "object" + number;
    const outer = this.pointersTo(number);
    const shapes: Shape[] = [{ id: id + "-name", kind: "text", x: 0, y: -30, text: name }];
    rows.forEach((row, r) => {
      const y = r * (ROW_HEIGHT + 2);
      const names = [...(outer.get(r) ?? []), ...(this.names.get(row) ?? [])];
      const label = rowLabel(id + "-row" + r, (names.length > 0 ? [...new Set(names)].join(", ") + " → " : "") + r, -width / 2, y);
      shapes.push({ ...label, state: names.length > 0 ? "focus" : undefined });
      const inner = this.pointersTo(row);
      this.cellsOf(this.step.heap[row] as HeapObject).forEach(({ text }, c) => {
        shapes.push({
          id: "object" + row + "-" + c + "-in" + r,
          kind: "box",
          x: c * width,
          y,
          text: isPicture ? text.replaceAll("'", "") : text,
          width: isPicture ? width - 2 : width - 4,
          height: ROW_HEIGHT - 2,
          state: this.hasChanged(row, c) ? "focus" : inner.has(c) ? "compare" : undefined,
        });
      });
    });
    const hidden = (object.length ?? 0) - rows.length;
    if (hidden > 0) {
      shapes.push({ id: id + "-more", kind: "text", x: 40, y: rows.length * (ROW_HEIGHT + 2), text: "and " + hidden + " more" });
    }
    return { shapes, links: [] };
  }

  // Objects that refer to each other

  private referencesOf(number: number): Reference[] {
    const references: Reference[] = [];
    const isNode = (value: Value): value is number => {
      const object = this.objectOf(value);
      return object?.kind === "object" && !isContainer(object);
    };
    for (const [field, value] of this.step.heap[number]?.fields ?? []) {
      const object = this.objectOf(value);
      if (isNode(value)) {
        references.push({ field, to: value });
      } else if (object?.entries !== undefined) {
        for (const [key, item] of object.entries) {
          if (isNode(item)) {
            references.push({ field, to: item, label: key.replace(/^(['"])(.*)\1$/, "$2") });
          }
        }
      } else {
        references.push(...(object?.items ?? []).filter(isNode).map((to) => ({ field, to })));
      }
    }
    return references;
  }

  /** The objects that belong to a chain or a tree, in the order in which they are found. */
  private findNodes(): Map<number, Reference[]> {
    const nodes = new Map<number, Reference[]>();
    const waiting = [...this.names.keys()].filter((number) => {
      const object = this.step.heap[number];
      const hasLinks = object?.fields?.some(([field]) => LINK_FIELDS.has(field)) || this.referencesOf(number).length > 0;
      return object?.kind === "object" && !isContainer(object) && hasLinks;
    });
    for (const start of waiting) {
      // Follow the references from here, level by level, but not to the end of a long chain.
      const ahead: [number: number, distance: number][] = [[start, 0]];
      for (let next = ahead.shift(); next !== undefined; next = ahead.shift()) {
        const [number, distance] = next;
        if (!nodes.has(number)) {
          const hasRoom = distance < MAX_CHAIN && nodes.size + ahead.length < MAX_NODES;
          const references = hasRoom ? this.referencesOf(number) : [];
          nodes.set(number, references);
          ahead.push(...references.map(({ to }): [number, number] => [to, distance + 1]));
        }
      }
    }
    return nodes;
  }

  private drawObjects(): Drawing {
    const nodes = this.findNodes();
    const forward = new Map<number, Reference[]>();
    const hasPrevious = new Set<number>();
    for (const [number, references] of nodes) {
      const leading = references.filter(({ field }) => !BACK_FIELDS.has(field));
      forward.set(number, leading);
      leading.forEach(({ to }) => hasPrevious.add(to));
    }
    // Begin with the objects to which no other one refers.
    const starts = [...nodes.keys()].filter((number) => !hasPrevious.has(number));
    const isTree = [...nodes.keys()].some((number) => {
      const fields = this.step.heap[number]?.fields ?? [];
      return (forward.get(number) ?? []).length > 1 || fields.some(([field]) => ["left", "right", "children"].includes(field));
    });
    const places = isTree
      ? this.placeTrees([...starts, ...nodes.keys()], forward)
      : placeChains([...starts, ...nodes.keys()], forward);

    const shapes: Shape[] = [];
    const links: Link[] = [];
    const isDouble = [...nodes.values()].some((references) => references.some(({ field }) => BACK_FIELDS.has(field)));
    for (const [number, references] of nodes) {
      const isCut = references.length === 0 && this.referencesOf(number).length > 0;
      shapes.push(this.drawNode(number, places.get(number) as Place, isTree, isCut));
      for (const { field, to, label } of references) {
        if (to !== number) {
          const isBack = BACK_FIELDS.has(field);
          links.push({
            id: ["link", number, field, label ?? "", to].join("-"),
            from: "node" + number,
            to: "node" + to,
            arrow: !isTree,
            text: label,
            state: isBack ? "muted" : undefined,
            ...(isDouble ? { shift: 6 } : {}),
          });
        }
      }
    }
    return { shapes, links: uniqueById(links) };
  }

  private drawNode(number: number, [x, y]: Place, isTree: boolean, isCut: boolean): Shape {
    const object = this.step.heap[number] as HeapObject;
    const values = (object.fields ?? []).filter(([, value]) => typeof value === "string") as [string, string][];
    const isLink = (field: string): boolean => LINK_FIELDS.has(field);
    const [first, ...others] = values.filter(([field, value]) => !isLink(field) && !["True", "False"].includes(value));
    const flags = values.filter(([, value]) => value === "True").map(([field]) => field);
    const text = first === undefined ? "" : first[1];
    const notes = [...others.map(([field, value]) => field + " " + value), ...flags];
    if (isCut) {
      notes.push("and more");
    }
    const before = this.before?.heap[number];
    const isNew = this.before !== null && before === undefined;
    const hasChanged = before !== undefined && JSON.stringify(before.fields) !== JSON.stringify(object.fields);
    const state: State | undefined = isNew || hasChanged ? "focus" : this.names.has(number) ? "compare" : undefined;
    return {
      id: "node" + number,
      kind: isTree ? "circle" : "box",
      x,
      y,
      text: text === "None" ? "" : text,
      width: isTree ? Math.max(36, text.length * 9 + 10) : cellWidth([text]),
      height: 36,
      state,
      note: notes.length > 0 ? notes.join(", ") : undefined,
      // The links of a binary tree would cross a text below the node.
      noteBeside: (object.fields ?? []).some(([field]) => field === "right"),
      tag: this.names.get(number)?.join(", "),
    };
  }

  /** Places trees side by side. Every object is placed once, even if the links are wrong. */
  private placeTrees(starts: number[], forward: Map<number, Reference[]>): Map<number, Place> {
    const places = new Map<number, Place>();
    // Trees whose nodes have more than a value need room for a text beside them.
    const hasNotes = starts.some((number) => {
      const simple = (this.step.heap[number]?.fields ?? []).filter(([field, value]) => !LINK_FIELDS.has(field) && typeof value === "string");
      return simple.length > 1;
    });
    const binaryWidth = hasNotes ? 60 : 46;
    const seen = new Set<number>();
    let column = 0;
    const visit = (number: number, depth: number): number => {
      seen.add(number);
      const references = (forward.get(number) ?? []).filter(({ to }) => !seen.has(to));
      const fields = this.step.heap[number]?.fields ?? [];
      const isBinary = fields.some(([field]) => field === "left") && fields.some(([field]) => field === "right");
      const visitAll = (some: Reference[]): number[] =>
        some.filter(({ to }) => !seen.has(to)).map(({ to }) => visit(to, depth + 1));
      let x: number;
      if (isBinary) {
        // A column of its own between the two sides.
        visitAll(references.filter(({ field }) => field !== "right"));
        x = column * binaryWidth;
        column += 1;
        visitAll(references.filter(({ field }) => field === "right"));
      } else {
        const children = visitAll(references);
        x = children.length > 0 ? ((children[0] as number) + (children.at(-1) as number)) / 2 : column * 52;
        column += children.length > 0 ? 0 : 1;
      }
      places.set(number, [x, depth * 78]);
      return x;
    };
    for (const start of starts) {
      if (!seen.has(start)) {
        visit(start, 0);
        column += 1;
      }
    }
    return places;
  }
}

type Place = [x: number, y: number];

/** Places chains below each other. A chain without a beginning becomes a ring. */
function placeChains(starts: number[], forward: Map<number, Reference[]>): Map<number, Place> {
  const places = new Map<number, Place>();
  let y = 0;
  for (const start of starts) {
    if (places.has(start)) {
      continue;
    }
    const chain: number[] = [];
    let current: number | undefined = start;
    while (current !== undefined && !places.has(current) && !chain.includes(current)) {
      chain.push(current);
      current = forward.get(current)?.[0]?.to;
    }
    if (current === start && chain.length > 2) {
      const radius = Math.max(70, chain.length * 16);
      chain.forEach((number, index) => {
        const [x, ringY] = ringPlace(index, chain.length, radius);
        places.set(number, [x + radius, y + ringY + radius]);
      });
      y += 2 * radius + 80;
    } else {
      chain.forEach((number, index) => places.set(number, [index * 92, y]));
      y += 80;
    }
  }
  return places;
}

/** Whether the object contains a data structure, such as a LinkedList, and is not a part of it. */
function isContainer(object: HeapObject): boolean {
  return object.kind === "object" && (object.fields ?? []).some(([field]) => field.startsWith("_"));
}

function cellWidth(texts: string[]): number {
  return Math.min(200, Math.max(44, ...texts.map((text) => text.length * 8.6 + 14)));
}

function uniqueById(links: Link[]): Link[] {
  return [...new Map(links.map((link) => [link.id, link])).values()];
}
