/** Animations for the topics "What computers can do" and "Life in a grid". */
import { graph, itemsOf, label, row, rowLabel, slotX } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

/** A text whose next character is highlighted. */
function reading(characters: readonly (number | string)[], current: number, x: number, y: number): Shape[] {
  return [
    rowLabel("text-name", "text", x - 24, y),
    ...row(itemsOf(characters, "character"), { x, y, notes: null, slots: false, states: Object.fromEntries(characters.map((_, index) => [index, index === current ? "focus" : index < current ? "muted" : undefined])) }),
  ];
}

const accepts: Animation = {
  title: "Is the number of ones even?",
  numbers: { label: "Text (0 or 1)", initial: [1, 0, 0, 1, 1], count: [1, 10] },
  frames(numbers) {
    const scene = new Recorder();
    const text = numbers.map((number) => Math.abs(number) % 2);
    const places = { even: 60, odd: 260 } as const;
    let state: keyof typeof places = "even";
    const show = (caption: string, current: number, used?: string, mark: State = "focus"): void => {
      const shapes: Shape[] = [
        ...reading(text, current, 0, 0),
        ...(["even", "odd"] as const).map((name): Shape => ({ id: name, kind: "box", x: places[name], y: 130, width: 80, height: 48, text: name, note: "a 0 changes nothing" , state: name === state ? mark : undefined })),
        label("start", "yes", 60, 88),
        label("no", "no", 260, 88),
      ];
      const links: Link[] = [
        { id: "to-odd", from: "even", to: "odd", arrow: true, text: "1", shift: -14, state: used === "even1" ? "focus" : undefined },
        { id: "to-even", from: "odd", to: "even", arrow: true, text: "1", shift: -14, state: used === "odd1" ? "focus" : undefined },
      ];
      scene.step(caption, shapes, links);
    };
    show("No character has been read yet. Zero ones: that is even.", -1);
    text.forEach((bit, index) => {
      const before: keyof typeof places = state;
      if (bit === 1) {
        state = before === "even" ? "odd" : "even";
      }
      show(bit === 1 ? "A 1 leads from “" + before + "” to “" + state + "”." : "A 0: the machine stays in “" + before + "”.", index, before + bit);
    });
    show("The text is over, and the state is “" + state + "”. So the answer is " + (state === "even" ? "yes." : "no."), text.length, undefined, state === "even" ? "done" : "wrong");
    return scene.frames;
  },
};

const nextStates: Animation = {
  title: "Does the text end with 01?",
  numbers: { label: "Text (0 or 1)", initial: [1, 0, 0, 1], count: [1, 10] },
  frames(numbers) {
    const scene = new Recorder();
    const text = numbers.map((number) => Math.abs(number) % 2);
    const names = ["a", "b", "c"];
    const edges = [{ from: 0, to: 1, weight: 0 }, { from: 1, to: 2, weight: 1 }];
    let states = new Set([0]);
    const show = (caption: string, current: number, used: Record<string, State> = {}, mark: State = "focus"): void => {
      const { shapes, links } = graph([[40, 110], [170, 110], [300, 110]], edges, { directed: true, names, states: Object.fromEntries([...states].map((node) => [node, mark])), linkStates: used, notes: ["0 and 1: stay here", undefined, "yes"] });
      scene.step(caption, [...reading(text, current, 0, 0), ...shapes], links);
    };
    const list = (): string => (states.size === 0 ? "no state" : [...states].sort().map((node) => names[node]).join(", "));
    show("There is one finger, on the state a.", -1);
    text.forEach((bit, index) => {
      const next = new Set<number>();
      const used: Record<string, State> = {};
      if (states.has(0)) {
        next.add(0);
        if (bit === 0) {
          next.add(1);
          used["0-1"] = "focus";
        }
      }
      if (states.has(1) && bit === 1) {
        next.add(2);
        used["1-2"] = "focus";
      }
      const lost = [...states].filter((node) => node !== 0 && !(node === 1 && bit === 1)).map((node) => names[node]);
      states = next;
      show("The character " + bit + ". Now the states are: " + list() + "." + (lost.length > 0 ? " There was no way from " + lost.join(", ") + "." : ""), index, used);
    });
    const yes = states.has(2);
    states = yes ? new Set([2]) : states;
    show(yes ? "One of the fingers is on c. So the answer is yes." : "No finger is on c. So the answer is no.", text.length, {}, yes ? "done" : "wrong");
    return scene.frames;
  },
};

const turing: Animation = {
  title: "A machine that turns every bit around",
  numbers: { label: "Tape (0 or 1)", initial: [1, 0, 1], count: [1, 7] },
  frames(numbers) {
    const scene = new Recorder();
    const tape: string[] = [...numbers.map((number) => String(Math.abs(number) % 2)), "_"];
    const rules = ["a   reads 0   writes 1   moves right", "a   reads 1   writes 0   moves right"];
    const show = (caption: string, position: number, rule = -1, state: State = "focus"): void =>
      scene.step(caption, [
        ...row(tape.map((text, index) => ({ id: "cell" + index, text })), { notes: null, states: { [position]: state } }),
        { id: "head", kind: "circle", x: slotX(position), y: 62, text: "a" },
        label("arrow", "↑", slotX(position), 34),
        ...rules.map((text, index): Shape => ({ id: "rule" + index, kind: "box", x: 110, y: 130 + index * 36, width: 300, height: 30, text, state: index === rule ? "compare" : undefined })),
      ]);
    show("The machine is in the state a, at the first cell.", 0);
    numbers.forEach((_, position) => {
      const symbol = tape[position] as string;
      show("It reads " + symbol + " in the state a, and finds the rule.", position, Number(symbol));
      tape[position] = symbol === "1" ? "0" : "1";
      show("It writes " + tape[position] + ". Then it moves to the right.", position, Number(symbol), "done");
    });
    show("The cell is empty. There is no rule for this, so the machine stops.", numbers.length, -1, "wrong");
    return scene.frames;
  },
};

const matches: Animation = {
  title: "Does go*al match gooal?",
  frames() {
    const scene = new Recorder();
    const [pattern, text] = [[..."go*al"], [..."gooal"]];
    const show = (caption: string, p: number, t: number, state: State = "focus"): void => {
      const used = (from: number, length: number, star = false): Record<number, State | undefined> =>
        Object.fromEntries(Array.from({ length }, (_, index) => [index, index < from ? "muted" : index === from || (star && index === from + 1) ? state : undefined]));
      scene.step(caption, [
        rowLabel("pattern-name", "pattern", -24, 0),
        ...row(itemsOf(pattern, "p"), { notes: null, slots: false, states: used(p, pattern.length, pattern[p + 1] === "*") }),
        rowLabel("text-name", "text", -24, 70),
        ...row(itemsOf(text, "t"), { y: 70, notes: null, slots: false, states: used(t, text.length) }),
      ]);
    };
    show("Both begin with a g. Take it away.", 0, 0);
    show("Now there is a star. First try: it stands for no o at all.", 1, 1);
    show("Then an a has to follow, but there is an o. This does not work, so go back.", 3, 1, "wrong");
    show("Second try: the star takes one o, and it may take more.", 1, 2);
    show("Again: if the star is finished, an a has to follow. But there is an o.", 3, 2, "wrong");
    show("So the star takes one more o.", 1, 3);
    show("The star is finished, and now there really is an a.", 3, 3, "done");
    show("The l fits, too.", 4, 4, "done");
    show("Both are empty. The text matches.", 5, 5, "done");
    return scene.frames;
  },
};

const rule: Animation = {
  title: "Eight bits are the rule",
  numbers: { label: "Rule from 0 to 255", initial: [30], count: [1, 1] },
  frames([first = 0]) {
    const scene = new Recorder();
    const number = ((first % 256) + 256) % 256;
    const cells = [0, 1, 1, 0, 1, 0, 0, 1, 0];
    const below: Array<number | null> = cells.map(() => null);
    const bit = (index: number): number => Math.floor(number / 2 ** index) % 2;
    const show = (caption: string, column = -1, used = -1): void => {
      scene.step(caption, [
        ...Array.from({ length: 8 }, (_, index): Shape => {
          const value = 7 - index;
          return { id: "bit" + value, kind: "box", x: index * 56 - 20, y: 0, width: 46, text: String(bit(value)), note: value.toString(2).padStart(3, "0"), state: value === used ? "compare" : undefined };
        }),
        ...row(itemsOf(cells, "cell"), { y: 100, notes: null, slots: false, states: column < 0 ? {} : { [column - 1]: "focus", [column]: "focus", [column + 1]: "focus" } }),
        ...row(below.map((cell, index) => (cell === null ? null : { id: "below" + index, text: String(cell) })), { y: 152, notes: null, states: { [column]: "done" } }),
      ]);
    };
    show("Rule " + number + " in binary. Below each bit is the case that it belongs to.");
    for (let column = 1; column < cells.length - 1; column += 1) {
      const above = cells.slice(column - 1, column + 2);
      const index = parseInt(above.join(""), 2);
      below[column] = bit(index);
      show("Above are " + above.join(" ") + ". This is the case number " + index + ", so the new cell is " + bit(index) + ".", column, index);
    }
    return scene.frames;
  },
};

const neighbors: Animation = {
  title: "The neighbors of a cell at the edge",
  frames() {
    const scene = new Recorder();
    const grid = ["#..#", "##..", "....", ".#.#"];
    let count = 0;
    const seen: string[] = [];
    const show = (caption: string, center: readonly [number, number], current?: readonly [number, number]): void =>
      scene.step(caption, [
        ...grid.flatMap((line, i) =>
          [...line].map((cell, j): Shape => {
            const id = i + "-" + j;
            const state: State | undefined = i === center[0] && j === center[1] ? "focus" : i === current?.[0] && j === current[1] ? "compare" : seen.includes(id) ? (cell === "#" ? "done" : "muted") : undefined;
            return { id, kind: "box", x: j * 44, y: i * 44, width: 40, height: 40, text: cell === "#" ? "#" : "", state };
          }),
        ),
        label("count", "neighbors: " + count, 250, 66),
      ]);
    const center = [0, 3] as const;
    show("How many living neighbors does this cell have?", center);
    for (const i of [-1, 0, 1]) {
      for (const j of [-1, 0, 1]) {
        if (i === 0 && j === 0) {
          continue;
        }
        const [row_, column] = [(center[0] + i + 4) % 4, (center[1] + j) % 4];
        const alive = grid[row_]?.[column] === "#";
        count += alive ? 1 : 0;
        const outside = i < 0 && j > 0 ? "Above and to the right: both lead to the other side. " : i < 0 ? "Above the first row is the last one. " : j > 0 ? "To the right of the last column is the first one. " : "";
        show(outside + (alive ? "This one is alive." : "This one is empty."), center, [row_, column]);
        seen.push(row_ + "-" + column);
      }
    }
    show("There are " + count + " living neighbors.", center);
    return scene.frames;
  },
};

export const automataAnimations: Record<string, Animation> = {
  "automata-accepts": accepts,
  "automata-matches": matches,
  "automata-next-states": nextStates,
  "automata-turing": turing,
  "cells-rule": rule,
  "cells-neighbors": neighbors,
};
