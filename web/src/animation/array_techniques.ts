/** Animations for the topic "Array techniques". */
import { itemsOf, label, pointer, row, rowLabel, SLOT } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

/** The same state for the positions from `low` up to, but not including, `high`. */
function range(low: number, high: number, state: State): Record<number, State> {
  return Object.fromEntries(Array.from({ length: Math.max(0, high - low) }, (_, i) => [low + i, state]));
}

const pair: Animation = {
  title: "Two numbers with the sum 14",
  frames() {
    const numbers = [2, 3, 7, 11, 15, 19];
    const target = 14;
    const scene = new Recorder();
    let [low, high] = [0, numbers.length - 1];
    const show = (caption: string, state: State = "compare"): void => {
      const states = { ...range(0, low, "muted"), ...range(high + 1, numbers.length, "muted"), [low]: state, [high]: state };
      scene.step(caption, [...row(itemsOf(numbers), { states }), pointer("low", low), pointer("high", high)]);
    };
    show("The numbers are sorted. Begin with the smallest and the largest one.");
    while (low < high) {
      const [small, large] = [numbers[low] as number, numbers[high] as number];
      const sum = small + " + " + large + " = " + (small + large);
      if (small + large === target) {
        show(sum + ". Found!", "done");
        break;
      }
      if (small + large < target) {
        show(sum + " is too small. " + small + " has the largest partner already, so it can never be enough.");
        low += 1;
        show("Forget " + small + ", and move low to the right.");
      } else {
        show(sum + " is too large. " + large + " has the smallest partner already, so it is always too much.");
        high -= 1;
        show("Forget " + large + ", and move high to the left.");
      }
    }
    return scene.frames;
  },
};

const slidingWindow: Animation = {
  title: "The longest part without a repetition",
  numbers: { label: "Songs", initial: [1, 2, 3, 1, 4, 3, 5], count: [1, 10] },
  frames(songs) {
    const scene = new Recorder();
    let [start, longest] = [0, 0];
    const show = (caption: string, end: number, states: Record<number, State> = {}): void => {
      scene.step(caption, [
        ...row(itemsOf(songs), { states: { ...range(0, start, "muted"), ...range(start, end, "compare"), ...states } }),
        ...(end > start ? [pointer("start", start)] : []),
        label("longest", "longest: " + longest, ((songs.length - 1) * SLOT) / 2, 112),
      ]);
    };
    show("The window is empty. Songs enter it on the right.", 0);
    songs.forEach((song, end) => {
      while (songs.slice(start, end).includes(song)) {
        const first = songs.indexOf(song, start);
        show("The next song is " + song + ", and it is in the window already. So " + songs[start] + " leaves on the left.", end, { [first]: "wrong", [end]: "focus" });
        start += 1;
      }
      const length = end - start + 1;
      const isLonger = length > longest;
      longest = Math.max(longest, length);
      show(song + " enters the window. Its length is " + length + (isLonger ? ", the longest so far." : "."), end + 1, { [end]: "focus" });
    });
    show("Each song has entered once, and left at most once. The longest part has " + longest + (longest === 1 ? " song." : " songs."), songs.length);
    return scene.frames;
  },
};

const NUMBERS = [3, 1, 4, 1, 5];

/** The numbers, and the sums below them. Each sum is between the numbers before and after it. */
function sumRows(sums: number[], numberStates: Record<number, State>, sumStates: Record<number, State>): Shape[] {
  return [
    rowLabel("numbers", "numbers", -SLOT / 2, 0),
    ...row(itemsOf(NUMBERS), { states: numberStates }),
    rowLabel("prefix", "prefix", -SLOT, 90),
    ...row(
      Array.from({ length: NUMBERS.length + 1 }, (_, i) => (i < sums.length ? { id: "sum" + i, text: String(sums[i]) } : null)),
      { x: -SLOT / 2, y: 90, name: "sum-slot", states: sumStates },
    ),
  ];
}

const prefixSums: Animation = {
  title: "Each sum is the last one plus one number",
  frames() {
    const scene = new Recorder();
    const sums = [0];
    scene.step("The sum of no numbers is 0.", sumRows(sums, {}, { 0: "focus" }));
    NUMBERS.forEach((number, index) => {
      const last = sums[index] as number;
      scene.step("The last sum is " + last + ", and the next number is " + number + ".", sumRows(sums, { [index]: "compare" }, { [index]: "compare" }));
      sums.push(last + number);
      const caption = last + " + " + number + " = " + (last + number) + ", the sum of the first " + (index === 0 ? "number." : index + 1 + " numbers.");
      scene.step(caption, sumRows(sums, range(0, index + 1, "done"), { [index + 1]: "focus" }));
    });
    return scene.frames;
  },
};

const rangeSum: Animation = {
  title: "The sum from position 1 up to 4",
  frames() {
    const scene = new Recorder();
    const sums = NUMBERS.reduce((all, number) => [...all, (all[all.length - 1] as number) + number], [0]);
    const [low, high] = [1, 4];
    const [before, upTo] = [sums[low] as number, sums[high] as number];
    scene.step("What is the sum of the numbers at the positions 1, 2 and 3?", sumRows(sums, range(low, high, "focus"), {}));
    scene.step("The first 4 numbers together are " + upTo + ". That is stored at position 4.", sumRows(sums, range(0, high, "compare"), { [high]: "compare" }));
    scene.step("This is too much by the first number. Its sum is " + before + ", stored at position 1.", sumRows(sums, { ...range(low, high, "compare"), ...range(0, low, "wrong") }, { [high]: "compare", [low]: "wrong" }));
    scene.step(upTo + " - " + before + " = " + (upTo - before) + ". One subtraction, no matter how long the range is.", sumRows(sums, range(low, high, "done"), { [high]: "done", [low]: "done" }));
    return scene.frames;
  },
};

const largestSum: Animation = {
  title: "The best part that ends here",
  numbers: { label: "Numbers", initial: [-2, 1, -3, 4, -1, 2, 1, -5, 4], count: [1, 10] },
  frames(numbers) {
    const scene = new Recorder();
    let start = 0;
    let best = { start: 0, end: 0, sum: numbers[0] as number };
    const sums: number[] = [];
    const show = (caption: string, states: Record<number, State>, sumStates: Record<number, State> = {}): void => {
      scene.step(caption, [
        rowLabel("numbers", "numbers", -SLOT / 2, 0),
        ...row(itemsOf(numbers), { states }),
        rowLabel("sums", "ending here", -SLOT / 2, 76),
        ...row(
          numbers.map((_, i) => (i < sums.length ? { id: "sum" + i, text: String(sums[i]) } : null)),
          { y: 76, name: "sum-slot", notes: null, states: sumStates },
        ),
      ]);
    };
    numbers.forEach((number, index) => {
      const last = sums[index - 1];
      let caption = "The only part that ends here is " + number + " itself.";
      if (last !== undefined && last < 0) {
        start = index;
        caption = "The sum before is " + last + ", which is negative. It only does harm, so begin again with " + number + ".";
      } else if (last !== undefined) {
        caption = "The sum before is " + last + ". It helps, so continue: " + last + (number < 0 ? " - " : " + ") + Math.abs(number) + " = " + (last + number) + ".";
      }
      sums.push(last === undefined || last < 0 ? number : last + number);
      const sum = sums[index] as number;
      if (sum > best.sum) {
        best = { start, end: index, sum };
      }
      show(caption, { ...range(0, start, "muted"), ...range(start, index + 1, "compare") }, { [index]: "focus" });
    });
    show("The largest of these sums is " + best.sum + ".", range(best.start, best.end + 1, "done"), { [best.end]: "done" });
    return scene.frames;
  },
};

const smallestTruck: Animation = {
  title: "The smallest truck for 3 days",
  frames() {
    const weights = [3, 2, 2, 4, 1, 4];
    const capacities = Array.from({ length: 13 }, (_, i) => i + 4);
    const daysFor = (capacity: number): number => {
      let [days, loaded] = [0, capacity];
      for (const weight of weights) {
        if (loaded + weight > capacity) {
          days += 1;
          loaded = 0;
        }
        loaded += weight;
      }
      return days;
    };
    const scene = new Recorder();
    const known = new Map<number, string>();
    let [low, high] = [0, capacities.length - 1];
    const show = (caption: string, states: Record<number, State> = {}): void => {
      scene.step(caption, [
        rowLabel("capacity", "capacity", -SLOT / 2, 0),
        ...row(itemsOf(capacities), {
          states: { ...range(0, low, "muted"), ...range(high + 1, capacities.length, "muted"), ...states },
          notes: (index) => known.get(index) ?? "",
        }),
        pointer("low", low),
        pointer("high", high, { line: low === high ? 1 : 0 }),
      ]);
    };
    show("The packages weigh 3, 2, 2, 4, 1 and 4. So the truck must carry at least 4, and 16 is always enough.");
    while (low < high) {
      const middle = Math.floor((low + high) / 2);
      const capacity = capacities[middle] as number;
      const days = daysFor(capacity);
      known.set(middle, days + " d");
      if (days <= 3) {
        show("A truck for " + capacity + " needs " + days + " days. That is enough, so all larger ones are ruled out.", { [middle]: "done" });
        high = middle;
      } else {
        show("A truck for " + capacity + " needs " + days + " days. That is too slow, and so are all smaller ones.", { [middle]: "wrong" });
        low = middle + 1;
      }
    }
    show("Only " + capacities[low] + " is left. It took " + known.size + " checks for " + capacities.length + " sizes.", { [low]: "done" });
    return scene.frames;
  },
};

export const arrayTechniqueAnimations: Record<string, Animation> = {
  "array-pair": pair,
  "array-window": slidingWindow,
  "array-prefix-sums": prefixSums,
  "array-range-sum": rangeSum,
  "array-largest-sum": largestSum,
  "array-truck": smallestTruck,
};
