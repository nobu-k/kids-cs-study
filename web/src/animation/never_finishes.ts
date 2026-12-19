/** Animations for the topic "Will it ever finish?". */
import { label } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape } from "./scene.js";

const largestTile: Animation = {
  title: "Squares that fit into the floor",
  frames() {
    const scale = 0.5;
    const scene = new Recorder();
    const done: Shape[] = [];
    // The part of the floor that has no tiles yet.
    let [left, top, width, height] = [0, 0, 1071, 462];
    const rest = (): Shape => ({
      id: "rest",
      kind: "slot",
      x: (left + width / 2) * scale,
      y: (top + height / 2) * scale,
      width: width * scale,
      height: height * scale,
      text: "",
    });
    scene.step("A floor of 1071 × 462. What is the largest square that fits into both sides?", [rest()]);
    while (width > 0 && height > 0) {
      const side = Math.min(width, height);
      const isWide = width >= height;
      const count = Math.floor(Math.max(width, height) / side);
      for (let i = 0; i < count; i += 1) {
        done.push({
          id: "tile-" + done.length,
          kind: "box",
          x: (left + side / 2) * scale,
          y: (top + side / 2) * scale,
          width: side * scale,
          height: side * scale,
          text: side > 100 ? String(side) : "",
          state: "compare",
        });
        if (isWide) {
          left += side;
          width -= side;
        } else {
          top += side;
          height -= side;
        }
      }
      const [longer, shorter] = [Math.max(width, height), Math.min(width, height)];
      const caption =
        shorter === 0
          ? count + " squares of " + side + " fit exactly. So 21 is the answer, after three steps."
          : count + " squares of " + side + " fit. A strip of " + longer + " × " + shorter + " is left: the same question again.";
      scene.step(caption, [...(shorter === 0 ? [] : [rest()]), ...done.map((tile) => ({ ...tile }))]);
      for (const tile of done) {
        tile.state = undefined;
      }
    }
    return scene.frames;
  },
};

const canSplit: Animation = {
  title: "Which sums can be reached?",
  numbers: { label: "Values", initial: [2, 3, 7, 8], count: [1, 6] },
  frames(numbers) {
    const values = numbers.map((value) => Math.min(Math.max(Math.round(Math.abs(value)), 1), 9));
    const total = values.reduce((sum, value) => sum + value, 0);
    const half = total / 2;
    const columns = 14;
    const scene = new Recorder();
    const reachable = new Set([0]);
    const place = (index: number): { x: number; y: number } => ({ x: (index % columns) * 44, y: 80 + Math.floor(index / columns) * 64 });
    const show = (caption: string, current: number, added: ReadonlySet<number>): void => {
      const coins = values.map((value, index): Shape => {
        const state = index === current ? "focus" : index < current ? "muted" : undefined;
        return { id: "coin-" + index, kind: "circle", x: index * 44, y: 0, text: String(value), state };
      });
      const sums = Array.from({ length: total + 1 }, (_, sum): Shape => {
        const isReached = reachable.has(sum);
        const state = added.has(sum) ? "focus" : isReached ? "done" : undefined;
        return { id: "sum-" + sum, kind: isReached ? "box" : "slot", ...place(sum), text: isReached ? String(sum) : "", note: sum === half ? "half" : undefined, state };
      });
      scene.step(caption, [...coins, ...sums]);
    };
    show("Without any coin, only the sum 0 can be reached.", -1, new Set([0]));
    values.forEach((value, index) => {
      const added = new Set([...reachable].map((sum) => sum + value).filter((sum) => !reachable.has(sum)));
      added.forEach((sum) => reachable.add(sum));
      show("The next coin is worth " + value + ". Add it to every sum that was reached before.", index, added);
    });
    const choices = 2 ** values.length;
    const answer = !Number.isInteger(half)
      ? "The total of " + total + " is odd, so it cannot be split."
      : "Half of the total is " + half + ", and it " + (reachable.has(half) ? "can" : "cannot") + " be reached.";
    show(answer + " There are " + choices + " choices, but never more than " + (total + 1) + " sums.", values.length, new Set(reachable.has(half) ? [half] : []));
    return scene.frames;
  },
};

const PLACES = [
  [13, 50],
  [54, 26],
  [95, 2],
  [35, 75],
  [76, 51],
  [16, 27],
  [57, 3],
] as const;

const shortTour: Animation = {
  title: "Always to the nearest place",
  frames() {
    const scene = new Recorder();
    const order = [0];
    const name = (index: number): string => "place-" + index;
    const distance = (a: number, b: number): number => {
      const [first, second] = [PLACES[a] as readonly [number, number], PLACES[b] as readonly [number, number]];
      return Math.hypot(first[0] - second[0], first[1] - second[1]);
    };
    const tour = (): Link[] =>
      order.slice(1).map((to, index) => ({ id: "leg-" + index, from: name(order[index] as number), to: name(to), state: "done" }));
    const show = (caption: string, links: Link[], here: number, next?: number): void => {
      const length = order.slice(1).reduce((sum, to, index) => sum + distance(order[index] as number, to), 0);
      const circles = PLACES.map(([x, y], index): Shape => {
        const state = index === here ? "focus" : index === next ? "compare" : order.includes(index) ? "done" : undefined;
        return { id: name(index), kind: "circle", x: x * 5, y: y * 3.6, text: String(index), state };
      });
      scene.step(caption, [...circles, label("length", "length so far: " + Math.round(length), 270, 320)], links);
    };
    show("Begin at place 0.", [], 0);
    while (order.length < PLACES.length) {
      const here = order[order.length - 1] as number;
      const left = PLACES.map((_, index) => index).filter((index) => !order.includes(index));
      const nearest = left.reduce((best, index) => (distance(here, index) < distance(here, best) ? index : best));
      const looks = left.map((index): Link => ({ id: "look-" + index, from: name(here), to: name(index), state: index === nearest ? "compare" : "muted" }));
      show("From place " + here + ", look at all places that are left. The nearest one is place " + nearest + ".", [...tour(), ...looks], here, nearest);
      order.push(nearest);
      show("Go there.", tour(), nearest);
    }
    order.push(0);
    show("No place is left, so go back home. It took only 21 looks at a place, instead of 720 tours.", tour(), 0);
    return scene.frames;
  },
};

export const neverFinishesAnimations: Record<string, Animation> = {
  "never-finishes-largest-tile": largestTile,
  "never-finishes-can-split": canSplit,
  "never-finishes-short-tour": shortTour,
};
