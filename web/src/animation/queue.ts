/** Animations for the topics "Queue" and "Deque". */
import { ArrayScene } from "./array.js";
import { itemsOf, label, pointer, ring, ringPlace, row, SLOT, type Item } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const CAPACITY = 6;
const RADIUS = 100;
const OUTSIDE = 190;

/** A buffer that is used as a ring. */
class RingScene extends Recorder {
  readonly buffer: Array<Item | null> = Array.from({ length: CAPACITY }, () => null);
  front = 0;
  length = 0;
  private created = 0;

  show(caption: string, states: Record<number, State> = {}, others: Shape[] = []): void {
    const [x, y] = ringPlace(this.front, CAPACITY, RADIUS);
    // Inside the ring: beside the slot, or above or below it.
    const place = x === 0 ? { x, y: y - 52 * Math.sign(y) } : { x: x - 50 * Math.sign(x), y };
    this.step(caption, [
      ...ring(this.buffer, { radius: RADIUS, states }),
      { id: "front", kind: "text", ...place, text: "front" },
      ...others,
    ]);
  }

  private outside(item: Item, side: number, state?: State): Shape {
    return { id: item.id, kind: "box", x: side * OUTSIDE, y: 0, text: item.text, width: 36, height: 36, state };
  }

  private create(value: number): Item {
    this.created += 1;
    return { id: "element" + this.created, text: String(value) };
  }

  pushBack(value: number, name: string): void {
    const item = this.create(value);
    const slot = (this.front + this.length) % CAPACITY;
    const sum = this.front + " + " + this.length;
    this.show(name + "(" + value + "): the slot is (" + sum + ") % " + CAPACITY + " = " + slot + ".", {}, [this.outside(item, -1, "focus")]);
    this.buffer[slot] = item;
    this.length += 1;
    this.show(slot < this.front ? "After the last slot comes slot 0. The elements continue there." : "The element is at the back now.", { [slot]: "focus" });
  }

  popFront(name: string): void {
    const slot = this.front;
    const item = this.buffer[slot] as Item;
    this.show(name + "(): the first element is in slot " + slot + ", where front is.", { [slot]: "compare" });
    this.buffer[slot] = null;
    this.front = (this.front + 1) % CAPACITY;
    this.length -= 1;
    this.show("Take it out. Only front moves, to slot " + this.front + ". All other elements stay where they are.", {}, [this.outside(item, 1, "done")]);
  }

  pushFront(value: number): void {
    const item = this.create(value);
    const slot = (this.front - 1 + CAPACITY) % CAPACITY;
    this.show("push_front(" + value + "): the slot before front is " + slot + (this.front === 0 ? ", because the last slot comes before slot 0." : "."), {}, [
      this.outside(item, -1, "focus"),
    ]);
    this.buffer[slot] = item;
    this.front = slot;
    this.length += 1;
    this.show("This slot is the new front.", { [slot]: "focus" });
  }

  popBack(): void {
    const slot = (this.front + this.length - 1) % CAPACITY;
    const item = this.buffer[slot] as Item;
    this.show("pop_back(): the last element is in slot (" + this.front + " + " + this.length + " - 1) % " + CAPACITY + " = " + slot + ".", { [slot]: "compare" });
    this.buffer[slot] = null;
    this.length -= 1;
    this.show("Take it out. front does not move.", {}, [this.outside(item, 1, "done")]);
  }
}

const queueRing: Animation = {
  title: "A queue in a ring",
  frames() {
    const scene = new RingScene();
    scene.show("The queue is empty. After slot 5 comes slot 0 again.");
    for (const value of [7, 2, 9, 5]) {
      scene.pushBack(value, "enqueue");
    }
    scene.popFront("dequeue");
    scene.popFront("dequeue");
    for (const value of [4, 8, 1]) {
      scene.pushBack(value, "enqueue");
    }
    scene.popFront("dequeue");
    scene.show("The elements from the first to the last one: " + elements(scene).join(", ") + ".");
    return scene.frames;
  },
};

function elements(scene: RingScene): string[] {
  return Array.from({ length: scene.length }, (_, i) => (scene.buffer[(scene.front + i) % CAPACITY] as Item).text);
}

const dequeRing: Animation = {
  title: "Both ends of a deque",
  frames() {
    const scene = new RingScene();
    scene.show("The deque is empty.");
    scene.pushBack(7, "push_back");
    scene.pushBack(2, "push_back");
    scene.pushFront(9);
    scene.pushFront(5);
    scene.popBack();
    scene.popFront("pop_front");
    scene.popBack();
    scene.popBack();
    scene.show("The deque is empty again. front may be anywhere now.");
    return scene.frames;
  },
};

const queueGrow: Animation = {
  title: "A larger buffer for a queue",
  frames() {
    const scene = new Recorder();
    const old: Array<Item | null> = itemsOf([9, 5, 7, 2]);
    const larger: Array<Item | null> = Array.from({ length: 8 }, () => null);
    const show = (caption: string, states: Record<number, State> = {}): void =>
      scene.step(caption, [
        ...row(old, { name: "old" }),
        pointer("front", 2),
        ...row(larger, { name: "new", y: 120, states }),
      ]);
    scene.step("All slots are in use. The first element is 7, in slot 2. The order of the queue is 7, 2, 9, 5.", [...row(old, { name: "old" }), pointer("front", 2)]);
    show("Create a buffer with twice as many slots.");
    for (let i = 0; i < 4; i += 1) {
      const slot = (2 + i) % 4;
      const item = old[slot] as Item;
      old[slot] = null;
      larger[i] = item;
      show("Element number " + i + " is in slot (2 + " + i + ") % 4 = " + slot + ". Move it to slot " + i + ".", { [i]: "focus" });
    }
    scene.step("The queue uses the new buffer, and front is 0.", [...row(larger, { name: "new" }), pointer("front", 0)]);
    return scene.frames;
  },
};

const rotateLeft: Animation = {
  title: "rotate_left(3)",
  frames() {
    const scene = new ArrayScene([1, 2, 3, 4, 5]);
    scene.show("From the first to the last element:", {}, [], [], { slots: false });
    for (let count = 1; count <= 3; count += 1) {
      const [first, ...others] = scene.items as Item[];
      scene.step("pop_front takes " + (first as Item).text + " away ...", [
        ...row([null, ...others], { slots: false }),
        { id: (first as Item).id, kind: "box", x: 2 * SLOT, y: -60, text: (first as Item).text, width: 36, height: 36, state: "focus" },
      ]);
      scene.items = [...others, first as Item];
      scene.show("... and push_back adds it at the back. That was number " + count + ".", { 4: "done" }, [], [], { slots: false });
    }
    return scene.frames;
  },
};

const dequeInsert: Animation = {
  title: "Inserting at the closer end",
  frames() {
    const scene = new Recorder();
    let items = itemsOf([10, 20, 30, 40, 50, 60]);
    let left = 0;
    const show = (caption: string, states: Record<number, State> = {}): void =>
      scene.step(caption, [...row(items, { x: left * SLOT, slots: false, states }), ...items.map((_, i) => label("at" + i, String(i), (left + i) * SLOT, 34))]);
    show("A deque, from the first to the last element.");
    const insert = (position: number, text: string): void => {
      const item = { id: "new" + text, text };
      const before = position;
      const behind = items.length - position;
      let at: number;
      if (before < behind) {
        show("insert(" + position + ", " + text + "): only " + before + " elements are before this position, but " + behind + " after it.", { [position]: "compare" });
        items = [item, ...items];
        left -= 1;
        at = 0;
        show("push_front adds it at the closer end.", { 0: "focus" });
      } else {
        show("insert(" + position + ", " + text + "): " + before + " elements are before this position, and only " + behind + " after it.", { [position]: "compare" });
        items = [...items, item];
        at = items.length - 1;
        show("push_back adds it at the closer end.", { [at]: "focus" });
      }
      while (at !== position) {
        const next = at < position ? at + 1 : at - 1;
        const changed = [...items];
        changed[at] = items[next] as Item;
        changed[next] = item;
        items = changed;
        at = next;
        show("Swap it with its neighbor.", { [at]: at === position ? "done" : "focus" });
      }
    };
    insert(2, "25");
    insert(5, "45");
    show("Only a few elements had to move each time.");
    return scene.frames;
  },
};

export const queueAnimations: Record<string, Animation> = {
  "queue-ring": queueRing,
  "queue-grow": queueGrow,
  "deque-ring": dequeRing,
  "rotate-left": rotateLeft,
  "deque-insert": dequeInsert,
};
