/** Animations for the topic "Linked list". */
import type { Item } from "./layout.js";
import { itemsOf } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const STEP = 78;

interface ChainOptions {
  /** The name of the variable that knows the first node. */
  name?: string;
  x?: number;
  y?: number;
  states?: Record<string, State | undefined>;
  /** The states of the links, by the id of the node where they begin. */
  linkStates?: Record<string, State | undefined>;
}

/** Nodes side by side. An arrow leads from each node to the next one, and to None at the end. */
function chain(items: ReadonlyArray<Item>, options: ChainOptions = {}): { shapes: Shape[]; links: Link[] } {
  const { name = "head", x = 0, y = 0, states = {}, linkStates = {} } = options;
  const shapes: Shape[] = [
    { id: name, kind: "text", x, y, text: name },
    ...items.map((item, index): Shape => ({
      id: item.id,
      kind: "box",
      x: x + (index + 1) * STEP,
      y,
      text: item.text,
      width: 44,
      height: 34,
      state: states[item.id],
    })),
    { id: name + "-none", kind: "text", x: x + (items.length + 1) * STEP, y, text: "None" },
  ];
  const ids = [name, ...items.map((item) => item.id), name + "-none"];
  const links = ids.slice(1).map((to, index): Link => {
    const from = ids[index] as string;
    return { id: "next-" + from, from, to, arrow: true, state: linkStates[from] };
  });
  return { shapes, links };
}

/** Replaces the goal of the arrow that begins at `from`. */
function redirect(links: Link[], from: string, to: string, state?: State): Link[] {
  return [...links.filter((link) => link.from !== from), { id: "next-" + from, from, to, arrow: true, state }];
}

const pushFront: Animation = {
  title: "push_front(7)",
  frames() {
    const scene = new Recorder();
    const [two, nine] = itemsOf([2, 9]) as [Item, Item];
    const seven: Item = { id: "seven", text: "7" };
    const { shapes, links } = chain([two, nine], { x: STEP });
    // Leave room for the new node.
    const moved = shapes.map((shape) => (shape.id === "head" ? { ...shape, x: 0 } : shape));
    const node: Shape = { id: seven.id, kind: "box", x: STEP, y: 70, text: "7", width: 44, height: 34, state: "focus" };
    scene.step("head leads to the first node, and each node leads to the next one.", moved, links);
    scene.step("Create a new node. Its next node is the old first one.", [...moved, node], redirect(links, seven.id, two.id, "focus"));
    scene.step("Now head leads to the new node.", [...moved, node], redirect(redirect(links, seven.id, two.id), "head", seven.id, "focus"));
    const after = chain([seven, two, nine]);
    scene.step("No other node had to change.", after.shapes, after.links);
    return scene.frames;
  },
};

/** Walks to the node before `position` and returns its index. */
function walk(scene: Recorder, items: Item[], position: number): number {
  let index = 0;
  for (;;) {
    const item = items[index] as Item;
    const { shapes, links } = chain(items, { states: { [item.id]: "focus" } });
    const found = index === position - 1;
    scene.step(
      (index === 0 ? "Start at the first node. " : "Follow the link to the next node. ") +
        (found ? "This is the node before position " + position + "." : "This is position " + index + ". Go on."),
      shapes,
      links,
    );
    if (found) {
      return index;
    }
    index += 1;
  }
}

const insert: Animation = {
  title: "insert(2, 5)",
  frames() {
    const scene = new Recorder();
    const items = itemsOf([7, 2, 9, 4]);
    const index = walk(scene, items, 2);
    const [before, after] = [items[index] as Item, items[index + 1] as Item];
    const five: Item = { id: "five", text: "5" };
    const { shapes, links } = chain(items, { states: { [before.id]: "compare" } });
    const node: Shape = { id: five.id, kind: "box", x: (index + 1.5) * STEP, y: 70, text: "5", width: 44, height: 34, state: "focus" };
    scene.step("Create a new node.", [...shapes, node], links);
    scene.step("Its next node is the one after " + before.text + ".", [...shapes, node], redirect(links, five.id, after.id, "focus"));
    scene.step("The link of " + before.text + " leads to the new node now. This is the only old link that changes.", [...shapes, node], redirect(redirect(links, five.id, after.id), before.id, five.id, "focus"));
    const result = chain([...items.slice(0, index + 1), five, ...items.slice(index + 1)], { states: { [five.id]: "done" } });
    scene.step("The new element is at position 2.", result.shapes, result.links);
    return scene.frames;
  },
};

const remove: Animation = {
  title: "remove(2)",
  frames() {
    const scene = new Recorder();
    const items = itemsOf([7, 2, 5, 9]);
    const index = walk(scene, items, 2);
    const [before, removed, after] = items.slice(index, index + 3) as [Item, Item, Item];
    const { shapes, links } = chain(items, { states: { [before.id]: "compare", [removed.id]: "wrong" } });
    scene.step("The node after it, " + removed.text + ", has to go.", shapes, links);
    const lowered = shapes.map((shape) => (shape.id === removed.id ? { ...shape, y: 60 } : shape));
    scene.step("Let the link of " + before.text + " lead to the node after " + removed.text + ".", lowered, redirect(links, before.id, after.id, "focus"));
    const result = chain(items.filter((item) => item !== removed));
    scene.step("Nobody can reach " + removed.text + " anymore.", result.shapes, result.links);
    return scene.frames;
  },
};

const reverse: Animation = {
  title: "Reversing a list",
  numbers: { label: "Elements", initial: [1, 2, 3, 4], count: [1, 7] },
  frames(values) {
    const scene = new Recorder();
    let rest = itemsOf(values);
    let reversed: Item[] = [];
    const show = (caption: string, states: Record<string, State> = {}, linkStates: Record<string, State> = {}): void => {
      const top = chain(reversed, { name: "reversed", states, linkStates });
      const bottom = chain(rest, { name: "rest", y: 80, states, linkStates });
      scene.step(caption, [...top.shapes, ...bottom.shapes], [...top.links, ...bottom.links]);
    };
    show("The reversed list is empty at first.");
    while (rest.length > 0) {
      const [first, ...others] = rest as [Item, ...Item[]];
      show("Take the first node, " + first.text + ". Remember where the rest begins.", { [first.id]: "focus" });
      rest = others;
      reversed = [first, ...reversed];
      show("Put it in front of the reversed list, by changing its link.", { [first.id]: "done" }, { [first.id]: "focus" });
    }
    show("The old list is empty. All links have been turned around, and no node was created.");
    return scene.frames;
  },
};

const split: Animation = {
  title: "Finding the middle",
  numbers: { label: "Elements", initial: [8, 3, 5, 1, 9], count: [1, 8] },
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    let [slow, fast] = [0, 0];
    const show = (caption: string): void => {
      const states = { [(items[fast] as Item).id]: "compare", [(items[slow] as Item).id]: "focus" } as const;
      const { shapes, links } = chain(items, { states });
      scene.step(
        caption,
        [
          ...shapes,
          { id: "slow", kind: "text", x: (slow + 1) * STEP, y: 34, text: "slow" },
          { id: "fast", kind: "text", x: (fast + 1) * STEP, y: 54, text: "fast" },
        ],
        links,
      );
    };
    show("Both walkers start at the first node.");
    while (fast + 2 < items.length) {
      slow += 1;
      fast += 2;
      show("slow takes one step while fast takes two.");
    }
    show("fast has no room for two more steps. So slow is at the end of the first half.");
    const first = chain(items.slice(0, slow + 1));
    const second = chain(items.slice(slow + 1), { name: "second", y: 80 });
    scene.step("Cut the link after slow. The rest is the second half.", [...first.shapes, ...second.shapes], [...first.links, ...second.links]);
    return scene.frames;
  },
};

const merge: Animation = {
  title: "Merging two sorted lists",
  frames() {
    const scene = new Recorder();
    let a = itemsOf([1, 4, 8], "a");
    let b = itemsOf([2, 3, 9], "b");
    const result: Item[] = [];
    const show = (caption: string, states: Record<string, State> = {}): void => {
      const parts = [chain(a, { name: "a", states }), chain(b, { name: "b", y: 60, states }), chain(result, { name: "result", y: 130, states })];
      scene.step(caption, parts.flatMap((part) => part.shapes), parts.flatMap((part) => part.links));
    };
    show("Both lists are sorted.");
    while (a.length > 0 && b.length > 0) {
      const [first, second] = [a[0] as Item, b[0] as Item];
      show("Compare the first elements: " + first.text + " and " + second.text + ".", { [first.id]: "compare", [second.id]: "compare" });
      const smaller = Number(second.text) < Number(first.text) ? second : first;
      if (smaller === first) {
        a = a.slice(1);
      } else {
        b = b.slice(1);
      }
      result.push(smaller);
      show(smaller.text + " is the smaller one. Its node moves to the end of the result.", { [smaller.id]: "done" });
    }
    const rest = [...a, ...b];
    a = [];
    b = [];
    result.push(...rest);
    show("One list is empty. Attach the rest of the other one as a whole.", Object.fromEntries(rest.map((item) => [item.id, "done" as const])));
    return scene.frames;
  },
};

export const linkedListAnimations: Record<string, Animation> = {
  "list-push-front": pushFront,
  "list-insert": insert,
  "list-remove": remove,
  "list-reverse": reverse,
  "list-split": split,
  "list-merge": merge,
};
