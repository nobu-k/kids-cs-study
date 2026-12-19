/** Animations for the topic "Vector". */
import { ArrayScene, range } from "./array.js";
import { itemsOf, pointer, row, type Item } from "./layout.js";
import { Recorder, type Animation, type NumberInput, type Shape, type State } from "./scene.js";

const CAPACITY = 4;

function numbers(initial: number[], max = 10, label = "Numbers"): NumberInput {
  return { label, initial, count: [1, max] };
}

/** Fills `items` with empty slots up to `capacity`. */
function padded(items: ReadonlyArray<Item | null>, capacity: number): Array<Item | null> {
  return Array.from({ length: capacity }, (_, index) => items[index] ?? null);
}

function capacityFor(length: number): number {
  let capacity = CAPACITY;
  while (capacity < length) {
    capacity *= 2;
  }
  return capacity;
}

function grow(scene: Recorder, items: Item[], generation: number): void {
  const old = { name: "buffer" + generation + "-" };
  const larger = { name: "buffer" + (generation + 1) + "-", y: 90 };
  const capacity = items.length;
  const empty = row(padded([], 2 * capacity), larger);
  scene.step("All " + capacity + " slots are in use. Create a buffer with " + 2 * capacity + " slots.", [
    ...row(items, old),
    ...empty,
  ]);
  for (let moved = 1; moved <= capacity; moved += 1) {
    scene.step("Move the element " + (items[moved - 1] as Item).text + " to the same position in the new buffer.", [
      ...row(items.map((item, i) => (i < moved ? null : item)), old),
      ...row(padded(items.slice(0, moved), 2 * capacity), { ...larger, states: { [moved - 1]: "focus" } }),
    ]);
  }
  scene.step("The vector uses the new buffer from now on. The old one is gone.", row(padded(items, 2 * capacity), { name: larger.name }));
}

const push: Animation = {
  title: "Adding elements at the end",
  numbers: numbers([7, 2, 9, 5, 4], 9, "Elements to push"),
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    let generation = 0;
    let capacity = CAPACITY;
    const name = (): string => "buffer" + generation + "-";
    scene.step("The vector is empty. It has room for " + CAPACITY + " elements.", row(padded([], capacity), { name: name() }));
    items.forEach((item, length) => {
      if (length === capacity) {
        grow(scene, items.slice(0, length), generation);
        generation += 1;
        capacity *= 2;
      }
      const slots = padded(items.slice(0, length), capacity);
      const waiting: Shape = { id: item.id, kind: "box", x: 0, y: -70, text: item.text, width: 36, height: 36, state: "focus" };
      scene.step("push(" + item.text + "): the length is " + length + ", so slot " + length + " is the first free one.", [
        ...row(slots, { name: name() }),
        waiting,
        pointer("length", length),
      ]);
      scene.step("Store " + item.text + " in slot " + length + ". The length is now " + (length + 1) + ".", [
        ...row(padded(items.slice(0, length + 1), capacity), { name: name(), states: { [length]: "focus" } }),
        ...(length + 1 < capacity ? [pointer("length", length + 1)] : []),
      ]);
    });
    return scene.frames;
  },
};

const pop: Animation = {
  title: "Removing the last element",
  numbers: numbers([7, 2, 9], 8),
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    const capacity = capacityFor(items.length);
    scene.step("The length is " + items.length + ", so the last element is in slot " + (items.length - 1) + ".", [
      ...row(padded(items, capacity), { states: { [items.length - 1]: "focus" } }),
      pointer("length - 1", items.length - 1),
    ]);
    for (let length = items.length - 1; length >= 0; length -= 1) {
      const item = items[length] as Item;
      scene.step("pop() returns " + item.text + ". The length is now " + length + ". No other element has moved.", [
        ...row(padded(items.slice(0, length), capacity)),
        { id: item.id, kind: "box", x: length * 44, y: -70, text: item.text, width: 36, height: 36, state: "done" },
      ]);
    }
    scene.step("The vector is empty. Another pop() is an error.", row(padded([], capacity)));
    return scene.frames;
  },
};

const growing: Animation = {
  title: "Moving to a larger buffer",
  frames() {
    const scene = new Recorder();
    const items = itemsOf([7, 2, 9, 5]);
    scene.step("All slots are in use. There is no room for another element.", row(items, { name: "buffer0-" }));
    grow(scene, items, 0);
    return scene.frames;
  },
};

const insert: Animation = {
  title: "Inserting at position 1",
  numbers: { label: "The new element, and then the others", initial: [8, 7, 2, 9, 5], count: [2, 9] },
  frames(values) {
    const scene = new Recorder();
    const [added, ...items] = itemsOf(values) as [Item, ...Item[]];
    const capacity = capacityFor(items.length + 1);
    const index = 1;
    const slots = padded(items, capacity);
    const waiting: Shape = { id: added.id, kind: "box", x: index * 44, y: -70, text: added.text, width: 36, height: 36, state: "focus" };
    scene.step("insert(1, " + added.text + "): slot 1 must become free.", [...row(slots), waiting]);
    for (let i = items.length; i > index; i -= 1) {
      slots[i] = slots[i - 1] as Item;
      slots[i - 1] = null;
      scene.step("Move " + (slots[i] as Item).text + " one slot to the right. Begin at the end, so that nothing is overwritten.", [
        ...row(slots, { states: { [i]: "compare" } }),
        waiting,
      ]);
    }
    slots[index] = added;
    scene.step("Now slot 1 is free. Store " + added.text + " there. The length is now " + (items.length + 1) + ".", row(slots, { states: { [index]: "focus" } }));
    return scene.frames;
  },
};

const remove: Animation = {
  title: "Removing the element at position 1",
  numbers: { label: "Numbers", initial: [7, 2, 9, 5], count: [2, 10] },
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    const slots: Array<Item | null> = [...items];
    const removed = items[1] as Item;
    const result: Shape = { id: removed.id, kind: "box", x: 44, y: -70, text: removed.text, width: 36, height: 36, state: "done" };
    scene.step("remove(1) should take out " + removed.text + ".", row(slots, { states: { 1: "focus" } }));
    slots[1] = null;
    scene.step("Remember " + removed.text + ", because it is the result. Now there is a hole.", [...row(slots), result]);
    for (let i = 1; i + 1 < items.length; i += 1) {
      slots[i] = slots[i + 1] as Item;
      slots[i + 1] = null;
      scene.step("Move " + (slots[i] as Item).text + " one slot to the left.", [...row(slots, { states: { [i]: "compare" } }), result]);
    }
    scene.step("The hole is at the end now. The length is " + (items.length - 1) + ", and the result is " + removed.text + ".", [...row(slots), result]);
    return scene.frames;
  },
};

const swapRemove: Animation = {
  title: "Removing without shifting",
  numbers: { label: "Numbers", initial: [7, 2, 9, 5, 4], count: [2, 10] },
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    const last = items.length - 1;
    const slots: Array<Item | null> = [...items];
    const removed = items[1] as Item;
    const result: Shape = { id: removed.id, kind: "box", x: 44, y: -70, text: removed.text, width: 36, height: 36, state: "done" };
    scene.step("swap_remove(1) should take out " + removed.text + ".", row(slots, { states: { 1: "focus" } }));
    slots[1] = null;
    scene.step("Now there is a hole in slot 1.", [...row(slots), result]);
    if (last > 1) {
      slots[1] = items[last] as Item;
      slots[last] = null;
      scene.step("Fill it with the last element, " + (items[last] as Item).text + ". This is a single step, however long the vector is.", [
        ...row(slots, { states: { 1: "compare" } }),
        result,
      ]);
    }
    scene.step("Done. The price: the order of the elements has changed.", [...row(slots), result]);
    return scene.frames;
  },
};

const reverse: Animation = {
  title: "Turning the order around",
  numbers: numbers([7, 2, 9, 5, 4]),
  frames(values) {
    const scene = new ArrayScene(values);
    const done: Record<number, State> = {};
    const half = Math.floor(values.length / 2);
    scene.show("Swap the elements in pairs, from the outside to the middle.");
    for (let i = 0; i < half; i += 1) {
      const j = values.length - 1 - i;
      scene.show("Positions " + i + " and " + j + " belong together.", { ...done, [i]: "compare", [j]: "compare" });
      scene.swap(i, j);
      done[i] = done[j] = "done";
      scene.show("Swap them.", { ...done });
    }
    scene.show(
      values.length % 2 === 1 ? "The element in the middle stays where it is. Everything is turned around." : "The two sides have met. Everything is turned around.",
      range(0, values.length, "done"),
    );
    return scene.frames;
  },
};

const indexOf: Animation = {
  title: "Looking at one element after the other",
  numbers: { label: "The element to find, and then the others", initial: [9, 7, 2, 9, 5, 4], count: [2, 10] },
  frames([wanted, ...values]) {
    const scene = new ArrayScene(values);
    const passed: Record<number, State> = {};
    scene.show("index_of(" + wanted + "): where is " + wanted + "?");
    for (let i = 0; i < values.length; i += 1) {
      if (values[i] === wanted) {
        scene.show("Position " + i + " contains " + wanted + ". Found it: the result is " + i + ".", { ...passed, [i]: "done" });
        return scene.frames;
      }
      scene.show("Position " + i + " contains " + values[i] + ", not " + wanted + ". Go on.", { ...passed, [i]: "compare" });
      passed[i] = "muted";
    }
    scene.show("No element is left. The vector does not contain " + wanted + ".", passed);
    return scene.frames;
  },
};

/** Shows how `keeps` decides which elements come to the front. */
function keeping(scene: ArrayScene, question: (index: number, kept: number) => string, keeps: (index: number, kept: number) => boolean): void {
  let kept = 0;
  const states = (): Record<number, State> => range(0, kept, "done");
  scene.show("kept counts the elements that stay. They are at the front.", {}, [pointer("kept", 0)]);
  for (let i = 0; i < scene.length; i += 1) {
    const pointers = [pointer("i", i), pointer("kept", kept, { line: i === kept ? 1 : 0 })];
    if (keeps(i, kept)) {
      scene.show(question(i, kept) + " Yes, keep it.", { ...states(), [i]: "focus" }, pointers);
      scene.swap(kept, i);
      kept += 1;
      scene.show(
        kept - 1 === i ? "It is already at position " + i + "." : "Swap it to position " + (kept - 1) + ".",
        { ...states(), [kept - 1]: "focus" },
        [pointer("i", i), ...(kept < scene.length ? [pointer("kept", kept, { line: i === kept ? 1 : 0 })] : [])],
      );
    } else {
      scene.show(question(i, kept) + " No, leave it where it is.", { ...states(), [i]: "wrong" }, pointers);
    }
  }
  scene.items = scene.items.map((item, index) => (index < kept ? item : null));
  scene.show("truncate(" + kept + ") removes the rest.", states());
}

const retain: Animation = {
  title: "Keeping the even numbers",
  numbers: numbers([7, 2, 9, 4, 6]),
  frames(values) {
    const scene = new ArrayScene(values);
    keeping(
      scene,
      (i) => "Is " + scene.at(i) + " even?",
      (i) => scene.at(i) % 2 === 0,
    );
    return scene.frames;
  },
};

const dedup: Animation = {
  title: "Dropping repeated neighbors",
  numbers: numbers([7, 7, 2, 2, 2, 7]),
  frames(values) {
    const scene = new ArrayScene(values);
    keeping(
      scene,
      (i, kept) => (kept === 0 ? "Is " + scene.at(i) + " the first element?" : "Is " + scene.at(i) + " different from the last kept element, " + scene.at(kept - 1) + "?"),
      (i, kept) => kept === 0 || scene.at(i) !== scene.at(kept - 1),
    );
    return scene.frames;
  },
};

export const vectorAnimations: Record<string, Animation> = {
  "vector-push": push,
  "vector-pop": pop,
  "vector-grow": growing,
  "vector-insert": insert,
  "vector-remove": remove,
  "vector-swap-remove": swapRemove,
  "vector-reverse": reverse,
  "vector-index-of": indexOf,
  "vector-retain": retain,
  "vector-dedup": dedup,
};
