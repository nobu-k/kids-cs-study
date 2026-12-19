/** Animations for the topic "Dynamic programming". */
import { label, rowLabel, table } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const CELL = 42;

const climbStairs: Animation = {
  title: "Each answer is the sum of the two before",
  numbers: { label: "Number of steps", initial: [6], count: [1, 1] },
  frames([wanted = 6]) {
    const steps = Math.min(Math.max(Math.abs(wanted), 2), 14);
    const scene = new Recorder();
    const ways: number[] = [];
    const show = (caption: string, states: Record<string, State> = {}): void => {
      const cells = [Array.from({ length: steps + 1 }, (_, i) => (i < ways.length ? String(ways[i]) : ""))];
      scene.step(caption, table(cells, { columns: cells[0]!.map((_, i) => String(i)), rows: ["ways"], states, cellSize: CELL }));
    };
    show("How many ways lead to step " + steps + "? Find it out for all smaller staircases first.");
    ways.push(1);
    show("For 0 steps there is one way: do nothing.", { "0-0": "done" });
    ways.push(1);
    show("For 1 step there is one way, too.", { "0-1": "done" });
    for (let i = 2; i <= steps; i += 1) {
      const [one, two] = [ways[i - 1] as number, ways[i - 2] as number];
      show("To step " + i + ", you come from step " + (i - 1) + " or from step " + (i - 2) + ".", { ["0-" + (i - 1)]: "compare", ["0-" + (i - 2)]: "compare" });
      ways.push(one + two);
      show(one + " + " + two + " = " + (one + two) + " ways.", { ["0-" + (i - 1)]: "compare", ["0-" + (i - 2)]: "compare", ["0-" + i]: "focus" });
    }
    show("There are " + ways[steps] + " ways to climb " + steps + " steps.", { ["0-" + steps]: "done" });
    return scene.frames;
  },
};

const coinTable: Animation = {
  title: "The fewest coins of 1, 3 and 4 for each amount",
  numbers: { label: "Amount", initial: [6], count: [1, 1] },
  frames([wanted = 6]) {
    const amount = Math.min(Math.max(Math.abs(wanted), 1), 14);
    const coins = [1, 3, 4];
    const scene = new Recorder();
    const fewest: number[] = [0];
    const show = (caption: string, states: Record<string, State> = {}, extra: Shape[] = []): void => {
      const cells = [Array.from({ length: amount + 1 }, (_, i) => (i < fewest.length ? String(fewest[i]) : ""))];
      scene.step(caption, [...table(cells, { columns: cells[0]!.map((_, i) => String(i)), rows: ["coins"], states, cellSize: CELL }), ...extra]);
    };
    show("The amount 0 needs no coins.", { "0-0": "done" });
    for (let current = 1; current <= amount; current += 1) {
      const possible = coins.filter((coin) => coin <= current);
      const states: Record<string, State> = Object.fromEntries(possible.map((coin) => ["0-" + (current - coin), "compare" as const]));
      const marks = possible.map((coin) => label("coin" + coin, "coin " + coin, (current - coin) * CELL, 42 + 18 * coins.indexOf(coin)));
      show("Amount " + current + ": the last coin can be " + possible.join(" or ") + ". Look up what the rest needs.", states, marks);
      const best = Math.min(...possible.map((coin) => fewest[current - coin] as number));
      fewest.push(best + 1);
      show("The smallest of these numbers is " + best + ". One more coin makes " + (best + 1) + ".", { ...states, ["0-" + current]: "focus" }, marks);
    }
    let rest = amount;
    const path: Record<string, State> = { ["0-" + rest]: "done" };
    const used: number[] = [];
    while (rest > 0) {
      const coin = coins.find((candidate) => candidate <= rest && fewest[rest - candidate] === (fewest[rest] as number) - 1) as number;
      used.push(coin);
      rest -= coin;
      path["0-" + rest] = "done";
    }
    show("Going back through the table shows the coins: " + used.join(" + ") + ".", path);
    return scene.frames;
  },
};

const knapsack: Animation = {
  title: "Which items for a capacity of 5?",
  frames() {
    const scene = new Recorder();
    const capacity = 5;
    const items = [
      { name: "lamp", weight: 1, value: 2 },
      { name: "radio", weight: 3, value: 5 },
      { name: "clock", weight: 4, value: 6 },
    ];
    const rows: number[][] = [];
    const show = (caption: string, states: Record<string, State> = {}): void => {
      const cells = Array.from({ length: items.length + 1 }, (_, r) => Array.from({ length: capacity + 1 }, (_, c) => String(rows[r]?.[c] ?? "")));
      const names = ["no items", ...items.map(({ name, weight, value }) => name + ": weighs " + weight + ", value " + value)];
      scene.step(caption, [
        ...table(cells, { columns: Array.from({ length: capacity + 1 }, (_, c) => String(c)), states, cellSize: CELL }),
        ...names.map((name, r) => rowLabel("item" + r, name, -CELL / 2, r * CELL)),
      ]);
    };
    rows.push(Array.from({ length: capacity + 1 }, () => 0));
    show("Without items, the value is 0 for each capacity.");
    items.forEach(({ name, weight, value }, index) => {
      const previous = rows[index] as number[];
      const row: number[] = [];
      rows.push(row);
      for (let c = 0; c <= capacity; c += 1) {
        const leave = previous[c] as number;
        const at = index + 1 + "-" + c;
        if (weight > c) {
          row.push(leave);
          show("Capacity " + c + ": the " + name + " is too heavy. Take over the " + leave + " from above.", { [index + "-" + c]: "compare", [at]: "focus" });
        } else {
          const take = value + (previous[c - weight] as number);
          row.push(Math.max(leave, take));
          show(
            "Capacity " + c + ": without the " + name + " " + leave + ", with it " + value + " + " + previous[c - weight] + " = " + take + ". " + (take > leave ? "Take it." : "Leave it."),
            { [index + "-" + c]: "compare", [index + "-" + (c - weight)]: "compare", [at]: "focus" },
          );
        }
      }
    });
    let c = capacity;
    const states: Record<string, State> = {};
    for (let r = items.length; r > 0; r -= 1) {
      const item = items[r - 1] as { name: string; weight: number };
      states[r + "-" + c] = "done";
      const [here, above] = [rows[r]![c] as number, rows[r - 1]![c] as number];
      if (here === above) {
        show("Go back: " + here + " is the same as above, so the " + item.name + " is not packed.", { ...states, [r - 1 + "-" + c]: "compare" });
      } else {
        show("Go back: " + here + " differs from the " + above + " above, so the " + item.name + " is packed. " + (c - item.weight) + " of the capacity is left.", {
          ...states,
          [r - 1 + "-" + c]: "compare",
        });
        c -= item.weight;
      }
    }
    return scene.frames;
  },
};

const editTable: Animation = {
  title: "From plan to lane",
  frames() {
    const scene = new Recorder();
    const [a, b] = ["plan", "lane"];
    const cells: string[][] = Array.from({ length: a.length + 1 }, () => Array.from({ length: b.length + 1 }, () => ""));
    const show = (caption: string, states: Record<string, State> = {}): void => {
      scene.step(caption, table(cells, { rows: ["", ...a], columns: ["", ...b], states, cellSize: CELL }));
    };
    const at = (i: number, j: number): number => Number(cells[i]?.[j]);
    const set = (i: number, j: number, value: number): void => {
      (cells[i] as string[])[j] = String(value);
    };
    show("Rows stand for the beginning of plan, columns for the beginning of lane.");
    for (let j = 0; j <= b.length; j += 1) {
      set(0, j, j);
    }
    show("First row: to turn nothing into the beginning of lane, insert its letters.", Object.fromEntries([...b, ""].map((_, j) => ["0-" + j, "focus" as const])));
    for (let i = 1; i <= a.length; i += 1) {
      set(i, 0, i);
    }
    show("First column: to turn the beginning of plan into nothing, delete its letters.", Object.fromEntries([...a, ""].map((_, i) => [i + "-0", "focus" as const])));
    for (let i = 1; i <= a.length; i += 1) {
      for (let j = 1; j <= b.length; j += 1) {
        const [left, right] = [a[i - 1] as string, b[j - 1] as string];
        const diagonal = i - 1 + "-" + (j - 1);
        if (left === right) {
          set(i, j, at(i - 1, j - 1));
          show(left + " and " + right + " are equal. Take over the " + at(i, j) + " from diagonally above.", { [diagonal]: "compare", [i + "-" + j]: "focus" });
        } else {
          const best = Math.min(at(i - 1, j - 1), at(i - 1, j), at(i, j - 1));
          set(i, j, best + 1);
          show(left + " and " + right + " are different. The smallest of the three neighbors is " + best + ", plus 1 for the change.", {
            [diagonal]: "compare",
            [i - 1 + "-" + j]: "compare",
            [i + "-" + (j - 1)]: "compare",
            [i + "-" + j]: "focus",
          });
        }
      }
    }
    let [i, j] = [a.length, b.length];
    const states: Record<string, State> = { [i + "-" + j]: "done" };
    show("The last entry is the result: " + at(i, j) + " changes.", states);
    while (i > 0 || j > 0) {
      const here = at(i, j);
      let change: string;
      if (i > 0 && j > 0 && a[i - 1] === b[j - 1]) {
        change = "keep " + a[i - 1];
        [i, j] = [i - 1, j - 1];
      } else if (i > 0 && j > 0 && at(i - 1, j - 1) === here - 1) {
        change = "replace " + a[i - 1] + " by " + b[j - 1];
        [i, j] = [i - 1, j - 1];
      } else if (i > 0 && at(i - 1, j) === here - 1) {
        change = "delete " + a[i - 1];
        i -= 1;
      } else {
        change = "insert " + b[j - 1];
        j -= 1;
      }
      states[i + "-" + j] = "done";
      show("The way back shows the changes: " + change + ".", { ...states });
    }
    return scene.frames;
  },
};

export const dynamicProgrammingAnimations: Record<string, Animation> = {
  "climb-stairs": climbStairs,
  "coin-table": coinTable,
  knapsack,
  "edit-table": editTable,
};
