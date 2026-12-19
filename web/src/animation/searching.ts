/** The animation of binary search. */
import { ArrayScene, range } from "./array.js";
import { pointer } from "./layout.js";
import type { Animation, Shape, State } from "./scene.js";

const binarySearch: Animation = {
  title: "Cutting the search range in half",
  numbers: { label: "The number to find, and then the others", initial: [14, 2, 4, 5, 7, 9, 11, 14, 20], count: [2, 13] },
  frames([wanted, ...rest]) {
    const target = wanted as number;
    const values = [...rest].sort((a, b) => a - b);
    const scene = new ArrayScene(values);
    let low = 0;
    let high = values.length;
    const outside = (): Record<number, State> => ({ ...range(0, low, "muted"), ...range(high, values.length, "muted") });
    const ends = (): Shape[] => [pointer("low", low), ...(high < values.length ? [pointer("high", high, { line: low === high ? 1 : 0 })] : [])];
    scene.show("The numbers are sorted. Where is " + target + "? It could be anywhere.", {}, ends());
    while (low < high) {
      const middle = Math.floor((low + high) / 2);
      const value = values[middle] as number;
      const states = { ...outside(), [middle]: "compare" as const };
      scene.show("Look at the middle of the range, position " + middle + ". It contains " + value + ".", states, ends());
      if (value === target) {
        scene.show(value + " is what we are looking for. The result is " + middle + ".", { ...outside(), [middle]: "done" }, ends());
        return scene.frames;
      }
      if (value < target) {
        low = middle + 1;
        scene.show(value + " is too small, and so is everything to the left of it. Go on to the right.", outside(), low < values.length ? ends() : []);
      } else {
        high = middle;
        scene.show(value + " is too large, and so is everything to the right of it. Go on to the left.", outside(), ends());
      }
    }
    scene.show("The range is empty, so the list does not contain " + target + ".", outside());
    return scene.frames;
  },
};

export const searchingAnimations: Record<string, Animation> = {
  "binary-search": binarySearch,
};
