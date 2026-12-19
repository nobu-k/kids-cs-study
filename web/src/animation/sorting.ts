/** Animations for the topic "Sorting". */
import { ArrayScene, range } from "./array.js";
import { itemsOf, label, pointer, row, rowLabel, SLOT, slotX, type Item } from "./layout.js";
import { Recorder, type Animation, type NumberInput, type Shape, type State } from "./scene.js";

function numbers(initial: number[], max = 8, label = "Numbers", min = 1): NumberInput {
  return { label, initial, count: [min, max] };
}

const insertionSort: Animation = {
  title: "Insertion sort with a gap",
  numbers: numbers([7, 2, 9, 5, 4]),
  frames(values) {
    const scene = new ArrayScene(values);
    scene.show("The first number alone is sorted. The sorted part will grow.", { 0: "done" });
    for (let i = 1; i < values.length; i += 1) {
      const item = scene.items[i] as Item;
      const number = scene.at(i);
      const held = (gap: number): Shape[] => [
        { id: item.id, kind: "box", x: slotX(gap), y: -60, text: item.text, width: 36, height: 36, state: "focus" },
      ];
      scene.items[i] = null;
      let gap = i;
      scene.show("Take out " + number + ". Its place is a gap now.", range(0, i, "done"), held(gap));
      while (gap > 0 && scene.at(gap - 1) > number) {
        const larger = scene.items[gap - 1] as Item;
        scene.items[gap] = larger;
        scene.items[gap - 1] = null;
        gap -= 1;
        scene.show(
          larger.text + " is larger than " + number + ". Move it into the gap.",
          { ...range(0, i + 1, "done"), [gap + 1]: "compare" },
          held(gap),
        );
      }
      const reason = gap === 0 ? "The gap is at the beginning. " : scene.at(gap - 1) + " is not larger than " + number + ". ";
      scene.items[gap] = item;
      scene.show(reason + "Put " + number + " into the gap.", { ...range(0, i + 1, "done"), [gap]: "focus" });
    }
    scene.show("All numbers are in the sorted part.", range(0, values.length, "done"));
    return scene.frames;
  },
};

const merge: Animation = {
  title: "Merging two sorted lists",
  numbers: numbers([2, 7, 9, 1, 5, 8], 10, "Numbers for the two lists", 2),
  frames(values) {
    const scene = new Recorder();
    const ascending = (a: number, b: number): number => a - b;
    const half = Math.ceil(values.length / 2);
    const items = itemsOf([...values.slice(0, half).sort(ascending), ...values.slice(half).sort(ascending)]);
    const [left, right] = [items.slice(0, half), items.slice(half)];
    const result: Item[] = [];
    const rightX = slotX(half + 1);
    let [i, j] = [0, 0];
    const show = (caption: string, compare: boolean, added = false): void => {
      const rest = (list: Item[], from: number): Array<Item | null> => list.map((item, index) => (index < from ? null : item));
      const slots = Array.from({ length: items.length }, (_, index) => result[index] ?? null);
      scene.step(caption, [
        rowLabel("left", "left", -SLOT / 2, 0),
        ...row(rest(left, i), { name: "left", states: { [i]: compare ? "compare" : undefined } }),
        label("right", "right", rightX + slotX(right.length) + 10, 0),
        ...row(rest(right, j), { name: "right", x: rightX, states: { [j]: compare ? "compare" : undefined } }),
        rowLabel("result", "result", -SLOT / 2, 100),
        ...row(slots, { name: "result", y: 100, states: { [result.length - 1]: added ? "focus" : undefined } }),
        ...(i < left.length ? [pointer("i", i)] : []),
        ...(j < right.length ? [pointer("j", j, { x: rightX })] : []),
      ]);
    };
    show("Both lists are sorted. i and j mark the first numbers that are left.", false);
    while (i < left.length && j < right.length) {
      const [a, b] = [left[i] as Item, right[j] as Item];
      show("Compare " + a.text + " and " + b.text + ".", true);
      const takeRight = Number(b.text) < Number(a.text);
      result.push(takeRight ? b : a);
      if (takeRight) {
        j += 1;
      } else {
        i += 1;
      }
      const reason = a.text === b.text ? "They are equal, so take the one from the left list." : (takeRight ? b : a).text + " is smaller. Append it to the result.";
      show(reason, false, true);
    }
    const restOf = i < left.length ? "left" : "right";
    result.push(...left.slice(i), ...right.slice(j));
    [i, j] = [left.length, right.length];
    show("One list is used up. Append what is left of the " + restOf + " one. It is sorted already.", false);
    return scene.frames;
  },
};

const mergeSort: Animation = {
  title: "Merge sort",
  numbers: numbers([7, 2, 9, 5, 1, 8]),
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    /** The place of each item: its level and its horizontal position. */
    const places = new Map<string, { x: number; y: number; state: State | undefined }>();
    const show = (caption: string): void =>
      scene.step(
        caption,
        items.map((item) => {
          const { x, y, state } = places.get(item.id) as { x: number; y: number; state: State | undefined };
          return { id: item.id, kind: "box", x, y, text: item.text, width: 36, height: 36, state };
        }),
      );
    const place = (part: Item[], x: number, depth: number, state?: State): void =>
      part.forEach((item, index) => places.set(item.id, { x: x + index * 40, y: depth * 62, state }));
    const text = (part: Item[]): string => part.map((item) => item.text).join(", ");

    const sort = (part: Item[], x: number, depth: number): Item[] => {
      if (part.length < 2) {
        place(part, x, depth, "done");
        show("A list with the single number " + text(part) + " is sorted.");
        return part;
      }
      const middle = Math.floor(part.length / 2);
      const gap = 70 / 2 ** depth;
      const [left, right] = [part.slice(0, middle), part.slice(middle)];
      const [leftX, rightX] = [x - gap / 2, x + middle * 40 + gap / 2];
      place(left, leftX, depth + 1);
      place(right, rightX, depth + 1);
      show("Split " + text(part) + " into two halves.");
      const sortedLeft = sort(left, leftX, depth + 1);
      const sortedRight = sort(right, rightX, depth + 1);
      place(sortedLeft, leftX, depth + 1, "compare");
      place(sortedRight, rightX, depth + 1, "compare");
      show("Both halves are sorted. Merge " + text(sortedLeft) + " and " + text(sortedRight) + ".");
      const merged: Item[] = [];
      let [i, j] = [0, 0];
      while (i < sortedLeft.length || j < sortedRight.length) {
        const [a, b] = [sortedLeft[i], sortedRight[j]];
        if (a !== undefined && (b === undefined || Number(a.text) <= Number(b.text))) {
          merged.push(a);
          i += 1;
        } else {
          merged.push(b as Item);
          j += 1;
        }
      }
      place(merged, x, depth, "done");
      show("The result is " + text(merged) + ".");
      return merged;
    };
    place(items, 0, 0);
    show("Sort these numbers.");
    sort(items, 0, 0);
    return scene.frames;
  },
};

/** Arranges a range in three groups. Returns where the equal numbers begin and end. */
function threeWay(scene: ArrayScene, low: number, high: number, outside: () => Record<number, State>): [number, number] {
  const pivot = scene.at(Math.floor((low + high) / 2));
  let [start, i, end] = [low, low, high];
  const show = (caption: string, extra: Record<number, State> = {}): void => {
    const pointers: Shape[] = [pointer("start", start)];
    if (i < high) {
      pointers.push(pointer("i", i, { line: i === start ? 1 : 0 }));
    }
    if (end < scene.length) {
      pointers.push(pointer("end", end, { line: end === start ? 2 : end === i ? 1 : 0 }));
    }
    scene.show(caption, { ...outside(), ...range(low, start, "done"), ...range(start, i, "focus"), ...range(end, high, "wrong"), ...extra }, pointers);
  };
  show("The pivot is " + pivot + ". Nothing has been looked at yet.");
  while (i < end) {
    const value = scene.at(i);
    show("Look at " + value + ".", { [i]: "compare" });
    if (value < pivot) {
      scene.swap(i, start);
      start += 1;
      i += 1;
      show(value + " is smaller than " + pivot + ". Swap it to start. start and i move on.");
    } else if (value > pivot) {
      end -= 1;
      scene.swap(i, end);
      show(value + " is larger than " + pivot + ". Move end to the left and swap. i stays, because the number there is new.");
    } else {
      i += 1;
      show(value + " is equal to the pivot. Only i moves on.");
    }
  }
  return [start, end];
}

const partition: Animation = {
  title: "Three groups in a single pass",
  numbers: numbers([5, 2, 9, 5, 1, 7, 5]),
  frames(values) {
    const scene = new ArrayScene(values);
    const [start, end] = threeWay(scene, 0, values.length, () => ({}));
    scene.show("Done. The equal numbers are at the positions from " + start + " to " + (end - 1) + ".", {
      ...range(0, start, "done"),
      ...range(start, end, "focus"),
      ...range(end, values.length, "wrong"),
    });
    return scene.frames;
  },
};

const quicksort: Animation = {
  title: "Quicksort with three groups",
  numbers: numbers([5, 2, 9, 5, 1, 7, 5]),
  frames(values) {
    const scene = new ArrayScene(values);
    const placed = new Set<number>();
    const sortRange = (low: number, high: number): void => {
      const states = (): Record<number, State> => ({
        ...range(0, low, "muted"),
        ...range(high, values.length, "muted"),
        ...Object.fromEntries([...placed].map((index) => [index, "done" as const])),
      });
      if (high - low < 2) {
        if (high - low === 1) {
          placed.add(low);
          scene.show("The single number " + scene.at(low) + " is sorted.", states());
        }
        return;
      }
      scene.show("Sort the positions from " + low + " to " + (high - 1) + ".", states());
      const [start, end] = threeWay(scene, low, high, states);
      for (let index = start; index < end; index += 1) {
        placed.add(index);
      }
      scene.show("The numbers equal to the pivot have found their final place.", states());
      sortRange(low, start);
      sortRange(end, high);
    };
    sortRange(0, values.length);
    scene.show("All numbers have found their final place.", range(0, values.length, "done"));
    return scene.frames;
  },
};

const countingSort: Animation = {
  title: "Counting instead of comparing",
  numbers: numbers([2, 0, 3, 2, 0, 2], 10, "Digits from 0 to 9"),
  frames(values) {
    const scene = new Recorder();
    const digits = values.map((value) => Math.abs(value) % 10);
    const limit = Math.max(...digits) + 1;
    const items = itemsOf(digits);
    const counts = Array.from({ length: limit }, () => 0);
    const show = (caption: string, top: Array<Item | null>, bottom: Array<Item | null>, state: { top?: number; count?: number; bottom?: number } = {}): void => {
      scene.step(caption, [
        rowLabel("name-numbers", "numbers", -SLOT / 2, 0),
        ...row(top, { name: "numbers", notes: null, states: { [state.top ?? -1]: "compare" } }),
        rowLabel("name-counts", "counts", -SLOT / 2, 75),
        ...row(
          counts.map((count, digit) => ({ id: "count" + digit, text: String(count) })),
          { name: "counts", y: 75, states: { [state.count ?? -1]: "focus" } },
        ),
        rowLabel("name-result", "result", -SLOT / 2, 165),
        ...row(bottom, { name: "result", y: 165, notes: null, states: { [state.bottom ?? -1]: "done" } }),
      ]);
    };
    const empty = items.map(() => null);
    show("There is a counter for each number from 0 to " + (limit - 1) + ". All are 0.", items, empty);
    digits.forEach((digit, index) => {
      counts[digit] = (counts[digit] as number) + 1;
      show("Count the " + digit + ": its counter is now " + counts[digit] + ".", items, empty, { top: index, count: digit });
    });
    show("Everything is counted. The numbers themselves are no longer needed.", empty, empty);
    const result: Array<Item | null> = [...empty];
    let position = 0;
    for (let digit = 0; digit < limit; digit += 1) {
      const times = counts[digit] as number;
      for (const item of items.filter((candidate) => candidate.text === String(digit))) {
        result[position] = item;
        position += 1;
      }
      show(
        "The counter of " + digit + " is " + times + ", so " + (times === 0 ? "write nothing." : "write " + digit + (times === 1 ? " once." : " " + times + " times.")),
        empty,
        [...result],
        { count: digit },
      );
    }
    return scene.frames;
  },
};

const radixSort: Animation = {
  title: "Radix sort with ten buckets",
  numbers: numbers([170, 45, 75, 90, 802, 24, 2, 66], 9),
  frames(values) {
    const scene = new Recorder();
    let items = itemsOf(values.map(Math.abs));
    const places = ["ones", "tens", "hundreds"];
    const bucketY = 230;
    const buckets: Shape[] = Array.from({ length: 10 }, (_, digit) => ({ id: "bucket" + digit, kind: "text", x: slotX(digit), y: bucketY + 34, text: String(digit) }));
    const show = (caption: string, waiting: Array<Item | null>, filled: Item[][], current?: string): void => {
      const shapes = row(waiting, { notes: null, states: { [waiting.findIndex((item) => item?.id === current)]: "focus" } });
      filled.forEach((bucket, digit) =>
        bucket.forEach((item, height) =>
          shapes.push({
            id: item.id,
            kind: "box",
            x: slotX(digit),
            y: bucketY - height * 24,
            text: item.text,
            width: 38,
            height: 22,
            state: item.id === current ? "focus" : undefined,
          }),
        ),
      );
      scene.step(caption, [...shapes, ...buckets]);
    };
    const none: Item[][] = Array.from({ length: 10 }, () => []);
    show("There is a bucket for each digit.", items, none);
    const largest = Math.max(...items.map((item) => Number(item.text)));
    for (let power = 1; Math.floor(largest / power) > 0; power *= 10) {
      const name = places[Math.log10(power)] ?? "next digits";
      const filled: Item[][] = Array.from({ length: 10 }, () => []);
      const waiting: Array<Item | null> = [...items];
      items.forEach((item, index) => {
        const digit = Math.floor(Number(item.text) / power) % 10;
        (filled[digit] as Item[]).push(item);
        waiting[index] = null;
        show("The " + name + " digit of " + item.text + " is " + digit + ". Put it on top of bucket " + digit + ".", [...waiting], filled.map((bucket) => [...bucket]), item.id);
      });
      items = filled.flat();
      show("Empty the buckets from 0 to 9, each from the bottom to the top. The numbers are in the order of the " + name + " now.", items, none);
    }
    show("No digits are left. The numbers are sorted.", items, none);
    return scene.frames;
  },
};

export const sortingAnimations: Record<string, Animation> = {
  "insertion-sort-shift": insertionSort,
  merge,
  "merge-sort": mergeSort,
  "three-way-partition": partition,
  "quicksort-three-way": quicksort,
  "counting-sort": countingSort,
  "radix-sort": radixSort,
};