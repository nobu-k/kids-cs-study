/** Animations for the topic "Logic gates": signals that flow through a circuit, and bits. */
import { label, row, rowLabel, type Item } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const GATES = {
  NAND: (a: number, b: number) => 1 - a * b,
  AND: (a: number, b: number) => a * b,
  OR: (a: number, b: number) => Math.max(a, b),
  XOR: (a: number, b: number) => (a === b ? 0 : 1),
  NOT: (a: number) => 1 - a,
} as const;

interface Gate {
  id: string;
  kind: keyof typeof GATES;
  x: number;
  y: number;
  from: readonly string[];
}

interface Circuit {
  title: string;
  /** The names and the heights of the inputs. */
  inputs: ReadonlyArray<readonly [name: string, y: number]>;
  gates: readonly Gate[];
  outputs: ReadonlyArray<readonly [name: string, from: string, y: number]>;
  /** The values of the inputs that are shown. */
  cases: ReadonlyArray<readonly number[]>;
}

const gate = (id: string, kind: Gate["kind"], x: number, y: number, ...from: string[]): Gate => ({ id, kind, x, y, from });

/** Lets the signals pass through all gates, for each case. */
function circuit({ title, inputs, gates, outputs, cases }: Circuit): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const right = Math.max(...gates.map(({ x }) => x)) + 110;
      const show = (caption: string, values: ReadonlyMap<string, number>, current?: string): void => {
        const stateOf = (id: string): State | undefined => {
          const value = values.get(id);
          return value === undefined ? undefined : value === 1 ? "focus" : "muted";
        };
        const shapes: Shape[] = [
          ...inputs.map(([name, y]): Shape => ({ id: name, kind: "circle", x: 0, y, text: String(values.get(name)), note: name, state: stateOf(name) })),
          ...gates.map(({ id, kind, x, y }): Shape => ({
            id,
            kind: "box",
            x,
            y,
            width: 64,
            text: kind,
            note: values.has(id) ? "gives " + values.get(id) : undefined,
            state: id === current ? "compare" : undefined,
          })),
          ...outputs.map(([name, from, y]): Shape => ({ id: "out-" + name, kind: "circle", x: right, y, text: values.has(from) ? String(values.get(from)) : "", note: name, state: stateOf(from) })),
        ];
        const links: Link[] = [
          ...gates.flatMap(({ id, from }) =>
            from.map((source, index): Link => ({
              id: source + "-" + id + "-" + index,
              from: source,
              to: id,
              state: stateOf(source),
              shift: from.length === 2 && from[0] === from[1] ? index * 12 - 6 : 0,
            })),
          ),
          ...outputs.map(([name, from]): Link => ({ id: from + "-out-" + name, from, to: "out-" + name, state: stateOf(from) })),
        ];
        scene.step(caption, shapes, links);
      };
      for (const one of cases) {
        const values = new Map(inputs.map(([name], index) => [name, one[index] ?? 0]));
        show("The inputs are " + inputs.map(([name]) => name + " = " + values.get(name)).join(", ") + ".", values);
        for (const { id, kind, from } of gates) {
          const [a = 0, b = 0] = from.map((source) => values.get(source) ?? 0);
          const result = GATES[kind](a, b);
          values.set(id, result);
          show(kind + " gets " + (from.length === 1 ? a : a + " and " + b) + ". It gives " + result + ".", values, id);
        }
        show("The result: " + outputs.map(([name, from]) => name + " = " + values.get(from)).join(", ") + ".", values);
      }
      return scene.frames;
    },
  };
}

const TWO = [
  ["a", 0],
  ["b", 90],
] as const;
const ALL_PAIRS = [
  [0, 0],
  [0, 1],
  [1, 0],
  [1, 1],
];

const notGate = circuit({
  title: "One wire for both inputs",
  inputs: [["a", 0]],
  gates: [gate("g", "NAND", 130, 0, "a", "a")],
  outputs: [["not a", "g", 0]],
  cases: [[0], [1]],
});

const andGate = circuit({
  title: "NAND, and the opposite of it",
  inputs: TWO,
  gates: [gate("g", "NAND", 120, 45, "a", "b"), gate("h", "NOT", 240, 45, "g")],
  outputs: [["a and b", "h", 45]],
  cases: ALL_PAIRS,
});

const orGate = circuit({
  title: "NAND with turned inputs",
  inputs: TWO,
  gates: [gate("na", "NOT", 110, 0, "a"), gate("nb", "NOT", 110, 90, "b"), gate("g", "NAND", 230, 45, "na", "nb")],
  outputs: [["a or b", "g", 45]],
  cases: ALL_PAIRS,
});

const xorGate = circuit({
  title: "At least one, but not both",
  inputs: TWO,
  gates: [gate("o", "OR", 130, 0, "a", "b"), gate("n", "NAND", 130, 90, "a", "b"), gate("g", "AND", 250, 45, "o", "n")],
  outputs: [["a xor b", "g", 45]],
  cases: ALL_PAIRS,
});

const halfAdder = circuit({
  title: "A digit and a carry",
  inputs: TWO,
  gates: [gate("x", "XOR", 140, 0, "a", "b"), gate("c", "AND", 140, 90, "a", "b")],
  outputs: [
    ["digit", "x", 0],
    ["carry", "c", 90],
  ],
  cases: ALL_PAIRS,
});

const fullAdder = circuit({
  title: "Three bits are added",
  inputs: [...TWO, ["carry", 180]],
  gates: [
    gate("x1", "XOR", 120, 0, "a", "b"),
    gate("c1", "AND", 120, 90, "a", "b"),
    gate("x2", "XOR", 250, 60, "x1", "carry"),
    gate("c2", "AND", 250, 150, "x1", "carry"),
    gate("o", "OR", 370, 150, "c1", "c2"),
  ],
  outputs: [
    ["digit", "x2", 60],
    ["new carry", "o", 150],
  ],
  cases: [
    [1, 0, 0],
    [1, 0, 1],
    [1, 1, 1],
  ],
});

const choose = circuit({
  title: "Two doors, and one of them is open",
  inputs: [
    ["a", 0],
    ["select", 90],
    ["b", 180],
  ],
  gates: [
    gate("n", "NOT", 110, 60, "select"),
    gate("x", "AND", 230, 15, "a", "n"),
    gate("y", "AND", 230, 150, "select", "b"),
    gate("o", "OR", 350, 90, "x", "y"),
  ],
  outputs: [["output", "o", 90]],
  cases: [
    [1, 0, 0],
    [1, 1, 0],
    [0, 1, 1],
  ],
});

/** Turns any number into one from 0 to `limit` - 1. */
const limited = (number: number, limit: number): number => ((number % limit) + limit) % limit;

const bitsOf = (number: number, count: number): number[] => Array.from({ length: count }, (_, index) => Math.floor(number / 2 ** index) % 2);

const toBits: Animation = {
  title: "Halve the number, and write down the remainder",
  numbers: { label: "Number from 0 to 255", initial: [13], count: [1, 1] },
  frames([first = 0]) {
    const scene = new Recorder();
    let number = limited(first, 256);
    const count = number < 16 ? 4 : 8;
    const start = number;
    const bits: Item[] = [];
    const show = (caption: string, current = -1): void =>
      scene.step(caption, [
        { id: "number", kind: "box", x: 0, y: 0, width: 60, text: String(number), note: "number" },
        rowLabel("bits-name", "bits", -20, 90),
        ...row(
          Array.from({ length: count }, (_, index) => bits[index] ?? null),
          { y: 90, states: { [current]: "focus" } },
        ),
      ]);
    show("Which bits does the number " + number + " have?");
    for (let index = 0; index < count; index += 1) {
      const bit = number % 2;
      bits.push({ id: "bit" + index, text: String(bit) });
      show(number + " is " + (bit === 1 ? "odd, so the next bit is 1." : "even, so the next bit is 0."), index);
      number = Math.floor(number / 2);
      show("Half of it, without the remainder, is " + number + ".", index);
    }
    show("These are the bits of " + start + ". The last digit comes first.");
    return scene.frames;
  },
};

const toNumber: Animation = {
  title: "Add up the values of the ones",
  numbers: { label: "Bits (0 or 1)", initial: [1, 0, 1, 1], count: [1, 8] },
  frames(numbers) {
    const scene = new Recorder();
    const bits = numbers.map((number) => Math.abs(number) % 2);
    const items = bits.map((bit, index): Item => ({ id: "bit" + index, text: String(bit) }));
    let sum = 0;
    const show = (caption: string, current: number): void => {
      const states = Object.fromEntries(bits.map((bit, index) => [index, index === current ? ("focus" as const) : index < current && bit === 1 ? ("done" as const) : undefined]));
      scene.step(caption, [...row(items, { states, notes: (index) => String(2 ** index) }), label("sum", "number: " + sum, ((bits.length - 1) * 44) / 2, 80)]);
    };
    show("Below each bit is its value. It doubles with each step.", -1);
    bits.forEach((bit, index) => {
      sum += bit * 2 ** index;
      show(bit === 1 ? "A 1: add its value, " + 2 ** index + "." : "A 0: nothing to add.", index);
    });
    show("The number is " + sum + ".", bits.length);
    return scene.frames;
  },
};

/** The bits as a row with the last digit on the right, as people write them. */
function written(id: string, name: string, bits: ReadonlyArray<number | null>, y: number, states: Record<number, State | undefined> = {}): Shape[] {
  return [
    rowLabel(id + "-name", name, -bits.length * 44 + 20, y),
    ...bits.flatMap((bit, index): Shape[] => [
      { id: id + "-slot" + index, kind: "slot", x: -index * 44, y, text: "" },
      ...(bit === null ? [] : [{ id: id + index, kind: "box" as const, x: -index * 44, y, width: 36, height: 36, text: String(bit), state: states[index] }]),
    ]),
  ];
}

const addNumbers: Animation = {
  title: "The carry wanders from adder to adder",
  numbers: { label: "Two numbers from 0 to 15", initial: [5, 7], count: [2, 2] },
  frames([first = 0, second = 0]) {
    const [a, b] = [limited(first, 16), limited(second, 16)];
    const [bitsA, bitsB] = [bitsOf(a, 4), bitsOf(b, 4)];
    const scene = new Recorder();
    const carries: Array<number | null> = [0, null, null, null];
    const sum: Array<number | null> = [null, null, null, null];
    const show = (caption: string, column = -1): void =>
      scene.step(caption, [
        ...written("carry", "carry", carries, 0, { [column]: "compare" }),
        ...written("a", "a = " + a, bitsA, 54, { [column]: "focus" }),
        ...written("b", "b = " + b, bitsB, 104, { [column]: "focus" }),
        ...written("sum", "sum", sum, 170, Object.fromEntries(sum.map((bit, index) => [index, bit === null ? undefined : ("done" as const)]))),
      ]);
    show("The first carry is 0. Begin on the right.");
    let lost = 0;
    for (let column = 0; column < 4; column += 1) {
      const total = (bitsA[column] ?? 0) + (bitsB[column] ?? 0) + (carries[column] ?? 0);
      sum[column] = total % 2;
      const carry = Math.floor(total / 2);
      if (column < 3) {
        carries[column + 1] = carry;
      } else {
        lost = carry;
      }
      show("Three bits are added: " + [bitsA[column], bitsB[column], carries[column]].join(" + ") + " = " + total + ". Write " + (total % 2) + ", carry " + carry + ".", column);
    }
    show(lost === 1 ? "The last carry does not fit into 4 bits. It is lost: " + (a + b - 16) + " instead of " + (a + b) + "." : "The result is " + (a + b) + ".");
    return scene.frames;
  },
};

const negate: Animation = {
  title: "Turn the bits around, and add 1",
  numbers: { label: "Number from 1 to 7", initial: [5], count: [1, 1] },
  frames([first = 0]) {
    const number = limited(first - 1, 7) + 1;
    const bits = bitsOf(number, 4);
    const turned = bits.map((bit) => 1 - bit);
    const result = bitsOf(16 - number, 4);
    const all = (state: State): Record<number, State> => ({ 0: state, 1: state, 2: state, 3: state });
    const scene = new Recorder();
    const one = written("n", String(number), bits, 0);
    const two = written("t", "turned", turned, 60);
    const three = written("r", "-" + number, result, 120, all("done"));
    scene.step("The bits of " + number + ".", one);
    scene.step("Turn every bit around.", [...one, ...written("t", "turned", turned, 60, all("focus"))]);
    scene.step("Add 1. These bits stand for -" + number + ".", [...one, ...two, ...three]);
    scene.step("The test: " + number + " + (-" + number + ") gives 1 0000 in binary. The first digit does not fit into 4 bits and gets lost. So it is 0.", [
      ...one,
      ...two,
      ...three,
      ...written("s", "sum", [0, 0, 0, 0], 190, all("compare")),
    ]);
    return scene.frames;
  },
};

const register: Animation = {
  title: "Round after round",
  frames() {
    const scene = new Recorder();
    let stored = [1, 0, 1, 0];
    const rounds: ReadonlyArray<readonly [number[], number]> = [
      [[0, 1, 1, 0], 0],
      [[0, 1, 1, 0], 1],
      [[1, 1, 1, 1], 0],
      [[1, 1, 1, 1], 1],
    ];
    const show = (caption: string, input: number[], write: number, state?: State): void => {
      const states = { 0: state, 1: state, 2: state, 3: state };
      scene.step(caption, [
        ...written("new", "new", input, 0, write === 1 ? { 0: "focus", 1: "focus", 2: "focus", 3: "focus" } : { 0: "muted", 1: "muted", 2: "muted", 3: "muted" }),
        { id: "write", kind: "circle", x: 70, y: 50, text: String(write), note: "write", state: write === 1 ? "focus" : "muted" },
        ...written("stored", "stored", stored, 100, states),
      ]);
    };
    for (const [input, write] of rounds) {
      show("New bits arrive, and write is " + write + ".", input, write);
      stored = write === 1 ? input : stored;
      show(write === 1 ? "The register takes the new bits." : "The register feeds its own output into itself: nothing changes.", input, write, write === 1 ? "done" : "compare");
    }
    return scene.frames;
  },
};

export const circuitAnimations: Record<string, Animation> = {
  "gates-not": notGate,
  "gates-and": andGate,
  "gates-or": orGate,
  "gates-xor": xorGate,
  "gates-half-adder": halfAdder,
  "gates-full-adder": fullAdder,
  "gates-choose": choose,
  "gates-to-bits": toBits,
  "gates-to-number": toNumber,
  "gates-add-numbers": addNumbers,
  "gates-negate": negate,
  "gates-register": register,
};
