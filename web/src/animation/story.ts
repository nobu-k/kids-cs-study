/**
 * Animations that are written down frame by frame, in a compact notation.
 *
 * In all texts, "~" stands for a space. A mark is a letter: f(ocus), c(ompare), d(one),
 * m(uted), w(rong) or x (a wall). A dot stands for no mark.
 */
import { binaryTree, label, rowLabel, tree, type BinaryNode, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const STATES: Readonly<Record<string, State>> = { f: "focus", c: "compare", d: "done", m: "muted", w: "wrong", x: "wall" };

const spaces = (text: string): string => text.replaceAll("~", " ");

const words = (text: string): string[] => text.split(" ").filter((word) => word !== "");

/** A text that begins at the left edge. */
function textLine(id: string, text: string, y: number): Shape {
  const shape = label(id, spaces(text), 0, y);
  return { ...shape, x: (text.length * 8.4) / 2 };
}

/** Makes a box of a circle whose text is too long for it. */
function fit(shape: Shape): Shape {
  return shape.text.length < 4 ? shape : { ...shape, kind: "box", width: shape.text.length * 8.4 + 14, height: 34 };
}

interface Line {
  name: string;
  /** Whether the positions are shown below the boxes. */
  numbered: boolean;
  items: string[];
  marks: string;
}

function parseLine(text: string): Line {
  const [, name = "", rest = ""] = /^(?:([^|]*?): )?(.*)$/.exec(text) ?? [];
  const [items = "", marks = ""] = rest.split("|");
  return { name: name.replace("#", ""), numbered: name.endsWith("#"), items: words(items), marks: marks.trim() };
}

function boxes(title: string, moving: boolean, frames: ReadonlyArray<readonly [caption: string, ...lines: string[]]>): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const parsed = frames.map(([caption, ...lines]) => ({ caption, lines: lines.map((line) => (line.startsWith("= ") ? line : parseLine(line))) }));
      const all = parsed.flatMap(({ lines }) => lines).filter((line) => typeof line === "object");
      const names = [...new Set(all.map(({ name }) => name))];
      const columnsOf = (name: string): number => Math.max(...all.filter((line) => line.name === name).map((line) => line.items.length));
      const boxWidth = (texts: readonly string[]): number => Math.max(38, ...texts.map((text) => text.length * 9 + 14));
      /**
       * The widths of the columns of a line. Lines with the same number of columns belong
       * together, and elements that move must fit everywhere.
       */
      const widthsOf = (name: string): number[] => {
        const related = names.filter((other) => moving || columnsOf(other) === columnsOf(name));
        const items = all.filter((line) => related.includes(line.name)).map((line) => line.items);
        return Array.from({ length: columnsOf(name) }, (_, column) => boxWidth(moving ? items.flat() : items.map((row) => row[column] ?? "")));
      };
      for (const { caption, lines } of parsed) {
        const shapes: Shape[] = [];
        const seen = new Map<string, number>();
        let y = 0;
        lines.forEach((line, index) => {
          if (typeof line === "string") {
            shapes.push(textLine("text" + index, line.slice(2), y));
            y += 40;
            return;
          }
          const widths = widthsOf(line.name);
          if (line.name !== "") {
            shapes.push(rowLabel("name" + index, spaces(line.name), -4, y));
          }
          let left = 0;
          const placed: Shape[] = [];
          line.items.forEach((item, column) => {
            const width = widths[column] as number;
            const place = { x: left + width / 2, y, width, height: 38 };
            left += width + 6;
            if (item === ".") {
              return;
            }
            const note = line.numbered ? String(column) : undefined;
            if (moving || item === "_" || line.numbered) {
              shapes.push({ id: "slot" + index + "-" + column, kind: "slot", text: "", note, ...place });
            }
            const state = STATES[line.marks[column] ?? "."];
            if (item === "_" && state === undefined) {
              return;
            }
            const count = seen.get(item) ?? 0;
            seen.set(item, count + 1);
            placed.push({ id: moving ? item + "#" + count : "box" + index + "-" + column, kind: "box", text: item === "_" ? "" : spaces(item), state, ...place });
          });
          shapes.push(...placed);
          y += line.numbered ? 68 : 52;
        });
        scene.step(caption, shapes);
      }
      return scene.frames;
    },
  };
}

/**
 * Lines of boxes that change their texts and states. A line is written as
 * "name: first second _ | .f." with the items and their marks; "_" is an empty place and
 * "." a gap. "name#: …" also shows the positions, and "= text" is a line of text.
 */
export const story = (title: string, ...frames: ReadonlyArray<readonly [caption: string, ...lines: string[]]>): Animation => boxes(title, false, frames);

/** Like `story`, but boxes with the same text move from frame to frame. */
export const moving = (title: string, ...frames: ReadonlyArray<readonly [caption: string, ...lines: string[]]>): Animation => boxes(title, true, frames);

/** The marks "5:f 3:d:a~note" as states and notes by name. */
function parseMarks(text: string): { states: Record<string, State | undefined>; notes: Record<string, string> } {
  const result = { states: {} as Record<string, State | undefined>, notes: {} as Record<string, string> };
  for (const word of words(text)) {
    const [name = "", mark = "", note] = word.split(":");
    result.states[name] = STATES[mark];
    if (note !== undefined) {
      result.notes[name] = spaces(note);
    }
  }
  return result;
}

interface Parsed {
  name: string;
  children: Array<Parsed | null>;
}

/** Reads "5(3(1,),8)". A missing child is null. */
function parseTree(text: string): Parsed | null {
  let at = 0;
  const node = (): Parsed | null => {
    const start = at;
    while (at < text.length && !"(),".includes(text[at] as string)) {
      at += 1;
    }
    const name = text.slice(start, at);
    const children: Array<Parsed | null> = [];
    if (text[at] === "(") {
      do {
        at += 1;
        children.push(node());
      } while (text[at] === ",");
      at += 1;
    }
    return name === "" ? null : { name, children };
  };
  return node();
}

type TreeFrame = readonly [caption: string, tree: string, marks?: string, text?: string];

function treeFrames(title: string, draw: (root: Parsed | null, marks: ReturnType<typeof parseMarks>) => { shapes: Shape[]; links: Link[] }, frames: readonly TreeFrame[]): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      for (const [caption, text, marks = "", extra] of frames) {
        const { shapes, links } = draw(parseTree(text), parseMarks(marks));
        scene.step(caption, extra === undefined ? shapes : [...shapes, textLine("text", extra, -56)], links);
      }
      return scene.frames;
    },
  };
}

/** Binary trees like "5(3(1,),8)", with marks like "5:f 3:d:a~note". The names must be different. */
export const binaryStory = (title: string, ...frames: readonly TreeFrame[]): Animation =>
  treeFrames(
    title,
    (root, { states, notes }) => {
      const convert = (node: Parsed | null | undefined): BinaryNode | null =>
        node === null || node === undefined ? null : { id: node.name, text: spaces(node.name), left: convert(node.children[0]), right: convert(node.children[1]), note: notes[node.name] };
      return binaryTree(convert(root), { states });
    },
    frames,
  );

/** Trees with any number of children, in the same notation. "name@text" shows only the text. */
export const treeStory = (title: string, ...frames: readonly TreeFrame[]): Animation =>
  treeFrames(
    title,
    (root, { states, notes }) => {
      const convert = (node: Parsed): TreeNode => {
        const [id = "", text = id] = node.name.split("@");
        return { id, text: spaces(text), note: notes[id], children: node.children.flatMap((child) => (child === null ? [] : [convert(child)])) };
      };
      if (root === null) {
        return { shapes: [], links: [] };
      }
      const textsOf = (node: TreeNode): string[] => [node.text, ...node.children.flatMap(textsOf)];
      const longest = Math.max(...textsOf(convert(root)).map((text) => text.length));
      const { shapes, links } = tree(convert(root), { states, columnWidth: Math.max(60, longest * 8.4 + 24) });
      return { shapes: shapes.map(fit), links };
    },
    frames,
  );

/**
 * A graph. The places are written as "A 0 0, B 100 50" and the edges as "A-B, B>C 4": with or
 * without a direction, and with a weight. Each frame has marks for the nodes and for the edges.
 */
export function graphStory(
  title: string,
  places: string,
  ...frames: ReadonlyArray<readonly [caption: string, edges: string, marks?: string, edgeMarks?: string, text?: string]>
): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const nodes = places.split(", ").map((place) => words(place));
      for (const [caption, edges, marks = "", edgeMarks = "", extra] of frames) {
        const { states, notes } = parseMarks(marks);
        const links = parseMarks(edgeMarks).states;
        const placeOf = (id: string | undefined): number[] => (nodes.find(([name = ""]) => name.split("@")[0] === id) ?? []).slice(1).map(Number);
        /** Whether an edge leaves the node downwards, so that it would cross a text below. */
        const hasEdgeBelow = (id: string): boolean =>
          edges.split(", ").some((edge) => {
            const ends = (words(edge)[0] ?? "").split(/[->]/);
            const [[x = 0, y = 0], [otherX = 0, otherY = 0]] = [placeOf(id), placeOf(ends.find((end) => end !== id))];
            return ends.includes(id) && otherY - y > 0.7 * Math.abs(otherX - x);
          });
        const shapes = nodes.map(([name = "", x = "0", y = "0"]): Shape => {
          const [id = "", text = id] = name.split("@");
          return fit({ id, kind: "circle", x: Number(x), y: Number(y), text: spaces(text), state: states[id], note: notes[id], noteAbove: hasEdgeBelow(id) });
        });
        scene.step(
          caption,
          extra === undefined ? shapes : [...shapes, textLine("text", extra, -56)],
          edges.split(", ").filter((edge) => edge !== "").map((edge): Link => {
            const [ends = "", weight] = words(edge);
            const [from = "", to = ""] = ends.split(/[->]/);
            return { id: ends, from, to, arrow: ends.includes(">"), text: weight, state: links[ends] };
          }),
        );
      }
      return scene.frames;
    },
  };
}

/**
 * A map of characters, with rows separated by "/". "#" is a wall, "." an empty cell, and a space
 * a gap. The marks have the same form.
 */
export function gridStory(title: string, ...frames: ReadonlyArray<readonly [caption: string, rows: string, marks?: string, text?: string]>): Animation {
  const size = 38;
  return {
    title,
    frames() {
      const scene = new Recorder();
      for (const [caption, rows, marks = "", extra] of frames) {
        const states = marks.split("/");
        const shapes = rows.split("/").flatMap((row, y) =>
          [...row].flatMap((character, x): Shape[] =>
            character === " "
              ? []
              : [
                  {
                    id: "cell" + x + "-" + y,
                    kind: "box",
                    x: x * size,
                    y: y * size,
                    width: size - 3,
                    height: size - 3,
                    text: "#.".includes(character) ? "" : character,
                    state: STATES[states[y]?.[x] ?? "."] ?? (character === "#" ? "wall" : undefined),
                  },
                ],
          ),
        );
        scene.step(caption, extra === undefined ? shapes : [...shapes, textLine("text", extra, rows.split("/").length * size + 6)]);
      }
      return scene.frames;
    },
  };
}
