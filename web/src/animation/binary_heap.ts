/** Animations for the topic "Binary heap". */
import { itemsOf, row, SLOT, type Item } from "./layout.js";
import { Recorder, type Animation, type Link, type NumberInput, type Shape, type State } from "./scene.js";

const WIDTH = 8 * 44;
const LEVEL = 58;

/** A heap as a tree and as an array. Both show the same elements. */
class HeapScene extends Recorder {
  items: Item[];

  constructor(values: number[]) {
    super();
    this.items = itemsOf(values);
  }

  show(caption: string, states: Record<number, State> = {}, others: Shape[] = []): void {
    const places = this.items.map((_, position): [number, number] => {
      const depth = Math.floor(Math.log2(position + 1));
      const index = position + 1 - 2 ** depth;
      return [((index + 0.5) * WIDTH) / 2 ** depth, depth * LEVEL];
    });
    const nodes = this.items.map((item, position): Shape => {
      const [x, y] = places[position] as [number, number];
      return { id: "node-" + item.id, kind: "circle", x, y, text: item.text, state: states[position] };
    });
    const links = this.items.slice(1).map((item, index): Link => {
      const parent = this.items[index >> 1] as Item;
      return { id: "link" + (index + 1), from: "node-" + parent.id, to: "node-" + item.id };
    });
    const depth = Math.floor(Math.log2(Math.max(this.items.length, 1)));
    const y = Math.max(depth, this.lowest) * LEVEL + 70;
    this.lowest = Math.max(depth, this.lowest);
    this.step(caption, [...nodes, ...row(this.items, { x: WIDTH / 2 - ((this.items.length - 1) * SLOT) / 2, y, states }), ...others], links);
  }

  private lowest = 0;

  at(position: number): number {
    return Number(this.items[position]?.text);
  }

  swap(i: number, j: number): void {
    const first = this.items[i] as Item;
    this.items[i] = this.items[j] as Item;
    this.items[j] = first;
  }

  siftUp(position: number): void {
    while (position > 0) {
      const parent = (position - 1) >> 1;
      if (this.at(parent) <= this.at(position)) {
        this.show(this.at(position) + " is not smaller than its parent " + this.at(parent) + ". It is in the right place.", { [position]: "done", [parent]: "compare" });
        return;
      }
      this.show(this.at(position) + " is smaller than its parent " + this.at(parent) + ". Swap them.", { [position]: "focus", [parent]: "compare" });
      this.swap(parent, position);
      position = parent;
      this.show("It is one level higher now.", { [position]: "focus" });
    }
    this.show("It has arrived at the top.", { 0: "done" });
  }

  siftDown(position: number): void {
    for (;;) {
      const left = 2 * position + 1;
      if (left >= this.items.length) {
        this.show(this.at(position) + " has no children. It stays here.", { [position]: "done" });
        return;
      }
      const right = left + 1;
      const child = right < this.items.length && this.at(right) < this.at(left) ? right : left;
      const compared: Record<number, State> = right < this.items.length ? { [left]: "compare", [right]: "compare" } : { [left]: "compare" };
      if (this.at(position) <= this.at(child)) {
        this.show("No child is smaller than " + this.at(position) + ". It stays here.", { ...compared, [position]: "done" });
        return;
      }
      this.show((right < this.items.length ? "The smaller child is " + this.at(child) : "The only child is " + this.at(child)) + ". It is smaller than " + this.at(position) + ". Swap them.", {
        ...compared,
        [position]: "focus",
      });
      this.swap(position, child);
      position = child;
      this.show(this.at(position) + " is one level lower now.", { [position]: "focus" });
    }
  }
}

function numbers(label: string, initial: number[], max = 10): NumberInput {
  return { label, initial, count: [1, max] };
}

const push: Animation = {
  title: "Adding elements to a heap",
  numbers: numbers("Elements to push", [5, 7, 3, 8, 2, 4]),
  frames(values) {
    const scene = new HeapScene([]);
    itemsOf(values).forEach((item, position) => {
      scene.items.push(item);
      scene.show("push(" + item.text + "): it goes to the next free place, position " + position + ".", { [position]: "focus" });
      scene.siftUp(position);
    });
    scene.show("The smallest element is at the top.", { 0: "done" });
    return scene.frames;
  },
};

/** Rearranges numbers to a heap without recording it. */
function heapOf(values: number[]): HeapScene {
  const scene = new HeapScene(values);
  for (let position = (values.length >> 1) - 1; position >= 0; position -= 1) {
    scene.siftDown(position);
  }
  scene.frames.length = 0;
  return scene;
}

const pop: Animation = {
  title: "Taking out the smallest element, again and again",
  numbers: numbers("Elements of the heap", [2, 3, 4, 8, 5, 7, 6]),
  frames(values) {
    const scene = heapOf(values);
    const result: string[] = [];
    scene.show("The smallest element is at the top.", { 0: "compare" });
    while (scene.items.length > 0) {
      const [smallest] = scene.items as [Item, ...Item[]];
      const last = scene.items.pop() as Item;
      result.push(smallest.text);
      const taken = "pop() returns " + smallest.text + ". ";
      if (scene.items.length === 0) {
        scene.show(taken + "The heap is empty. The results were " + result.join(", ") + ": they are sorted.");
        break;
      }
      scene.items[0] = last;
      scene.show(taken + "The last element, " + last.text + ", fills the gap at the top.", { 0: "focus" });
      scene.siftDown(0);
    }
    return scene.frames;
  },
};

const replace: Animation = {
  title: "The three largest of seven numbers",
  frames() {
    const scene = new HeapScene([4, 9, 7]);
    const show = (caption: string, states: Record<number, State> = {}): void => scene.show(caption, states);
    show("The first three numbers are 4, 9 and 7. The smallest of them is at the top.", { 0: "compare" });
    for (const value of [6, 3, 8, 5]) {
      const smallest = scene.at(0);
      if (value <= smallest) {
        show("The next number is " + value + ". It is not larger than " + smallest + ", so it is not one of the three largest.", { 0: "compare" });
        continue;
      }
      scene.items[0] = { id: "new" + value, text: String(value) };
      show("The next number is " + value + ". It is larger than " + smallest + " and takes its place at the top.", { 0: "focus" });
      scene.siftDown(0);
    }
    show("The three largest numbers are 9, 8 and 7. The heap never had more than three elements.");
    return scene.frames;
  },
};

const heapify: Animation = {
  title: "Repairing a tree from the bottom up",
  numbers: numbers("Elements", [9, 6, 8, 2, 5, 3, 7]),
  frames(values) {
    const scene = new HeapScene(values);
    const inner = values.length >> 1;
    scene.show("The elements are in any order. This is not a heap yet.");
    scene.show(
      "The elements without children are tiny heaps already. Begin before them" + (inner > 0 ? ", at position " + (inner - 1) : "") + ".",
      Object.fromEntries(values.flatMap((_, position) => (position >= inner ? [[position, "done" as const]] : []))),
    );
    for (let position = inner - 1; position >= 0; position -= 1) {
      scene.show("Position " + position + ": everything below " + scene.at(position) + " is in order. Let it sink.", { [position]: "focus" });
      scene.siftDown(position);
    }
    scene.show("All elements are in order now. The smallest one is at the top.", { 0: "done" });
    return scene.frames;
  },
};

export const binaryHeapAnimations: Record<string, Animation> = {
  "heap-push": push,
  "heap-pop": pop,
  "heap-replace": replace,
  heapify,
};
