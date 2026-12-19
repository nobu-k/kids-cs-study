/** Animations for the topic "LRU cache". */
import { label } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

interface Entry {
  key: string;
  value: number;
}

const STEP = 92;

/** Draws the list. A line between two entries means that both know each other. */
function list(entries: Entry[], states: Record<string, State> = {}, lifted: Entry | null = null, liftedX = 0): { shapes: Shape[]; links: Link[] } {
  const shapes: Shape[] = [
    { id: "ends-left", kind: "box", x: 0, y: 0, text: "ends", width: 50, height: 36, state: "muted" },
    ...entries.map((entry, index): Shape => ({
      id: "entry-" + entry.key,
      kind: "box",
      x: (index + 1) * STEP,
      y: 0,
      text: entry.key + "=" + entry.value,
      width: 56,
      height: 36,
      state: states[entry.key],
    })),
    { id: "ends-right", kind: "box", x: (entries.length + 1) * STEP, y: 0, text: "ends", width: 50, height: 36, state: "muted" },
    label("recent", "most recently used", STEP, -44),
    label("oldest", "least recently used", Math.max(entries.length, 3) * STEP, 46),
  ];
  const order = ["ends-left", ...entries.map((entry) => "entry-" + entry.key), "ends-right"];
  const links: Link[] = order.slice(1).map((id, index) => ({ id: order[index] + ":" + id, from: order[index] as string, to: id }));
  if (lifted !== null) {
    shapes.push({ id: "entry-" + lifted.key, kind: "box", x: liftedX, y: -92, text: lifted.key + "=" + lifted.value, width: 56, height: 36, state: "focus" });
  }
  return { shapes, links };
}

const unlink: Animation = {
  title: "Taking A out of the list",
  frames() {
    const scene = new Recorder();
    const place = (key: string, x: number, y: number, state?: State): Shape => ({ id: key, kind: "box", x, y, text: key, width: 44, height: 36, state });
    const shapes = [place("ends", 0, 0, "muted"), place("C", 110, 0), place("A", 220, 0, "focus"), place("B", 330, 0), place("ends ", 440, 0, "muted")];
    const arrow = (from: string, to: string, state?: State): Link => ({ id: from + ">" + to, from, to, arrow: true, state });
    const order = ["ends", "C", "A", "B", "ends "];
    const all = order.slice(1).map((key, index) => ({ id: order[index] + "-" + key, from: order[index] as string, to: key }));
    scene.step("Each line stands for two links: next to the right, and previous to the left.", shapes, all);
    const lifted = shapes.map((shape) => (shape.id === "A" ? { ...shape, y: 80 } : shape));
    const others = all.filter((link) => link.from !== "A" && link.to !== "A");
    const old = [arrow("A", "C", "muted"), arrow("A", "B", "muted")];
    scene.step("The neighbors of A are C and B. They have to know each other from now on.", lifted, [...others, ...old, arrow("C", "A", "compare"), arrow("B", "A", "compare")]);
    scene.step("The next entry of C is B.", lifted, [...others, ...old, arrow("C", "B", "focus"), arrow("B", "A", "compare")]);
    scene.step("The previous entry of B is C.", lifted, [...others, ...old, { id: "C-B", from: "C", to: "B", state: "focus" }]);
    scene.step(
      "Whoever walks through the list does not meet A anymore, in either direction.",
      shapes.filter((shape) => shape.id !== "A").map((shape, index) => ({ ...shape, x: 55 + index * 110 })),
      [...others, { id: "C-B", from: "C", to: "B" }],
    );
    return scene.frames;
  },
};

const cache: Animation = {
  title: "A cache with room for three entries",
  frames() {
    const scene = new Recorder();
    let entries: Entry[] = [];
    const show = (caption: string, states: Record<string, State> = {}, lifted: Entry | null = null, x = 0): void => {
      const { shapes, links } = list(entries, states, lifted, x);
      scene.step(caption, shapes, links);
    };
    const moveToFront = (entry: Entry, caption: string): void => {
      const index = entries.indexOf(entry);
      show("The dictionary finds " + entry.key + " at once. " + caption, { [entry.key]: "focus" });
      entries = entries.filter((other) => other !== entry);
      show("unlink: its neighbors are connected with each other.", {}, entry, (index + 1) * STEP);
      entries = [entry, ...entries];
      show("link_first: " + entry.key + " is the most recently used entry now.", { [entry.key]: "done" });
    };
    const put = (key: string, value: number): void => {
      const call = "put(" + key + ", " + value + "): ";
      const known = entries.find((entry) => entry.key === key);
      if (known !== undefined) {
        show(call + key + " is there already.", { [key]: "compare" });
        known.value = value;
        moveToFront(known, "It gets the new value.");
        return;
      }
      if (entries.length === 3) {
        const oldest = entries[2] as Entry;
        show(call + "the cache is full. " + oldest.key + " was not used for the longest time.", { [oldest.key]: "wrong" });
        entries = entries.slice(0, 2);
        show("drop_oldest: " + oldest.key + " disappears from the list and from the dictionary.");
      }
      const entry = { key, value };
      entries = [entry, ...entries];
      show(call + "the new entry comes first.", { [key]: "done" });
    };
    const get = (key: string): void => {
      const entry = entries.find((candidate) => candidate.key === key);
      if (entry === undefined) {
        show("get(" + key + "): the dictionary does not know it. The result is None.");
      } else {
        show("get(" + key + "): the result is " + entry.value + ".", { [key]: "compare" });
        moveToFront(entry, "Now move it to the beginning.");
      }
    };
    show("The cache is empty.");
    put("A", 1);
    put("B", 2);
    put("C", 3);
    get("A");
    put("D", 4);
    get("B");
    put("C", 7);
    return scene.frames;
  },
};

export const lruCacheAnimations: Record<string, Animation> = {
  unlink,
  "lru-cache": cache,
};
