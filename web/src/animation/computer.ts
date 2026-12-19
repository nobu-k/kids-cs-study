/** Animations for the topics "A tiny computer" and "Machine code". */
import { label, row, rowLabel, SLOT } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

type Instruction = readonly [name: string, number?: number];

const LINE = 24;

/** Runs a program on the tiny computer, and shows each step. */
function computer(title: string, program: readonly Instruction[], memory: readonly number[], notes: readonly string[], start = { value: 0 }): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const cells = [...memory];
      const output: number[] = [];
      let value = start.value;
      let position = 0;
      const middle = ((program.length - 1) * LINE) / 2;
      const show = (caption: string, states: { memory?: Record<number, State>; register?: State } = {}): void => {
        const lines = program.map(([name, number], index): Shape => ({
          id: "line" + index,
          kind: "box",
          x: 60,
          y: index * LINE,
          width: 150,
          height: LINE - 3,
          text: number === undefined ? name : name + " " + number,
          state: index === position ? "focus" : undefined,
        }));
        const numbers = program.map((_, index) => label("number" + index, String(index), -32, index * LINE));
        scene.step(caption, [
          ...lines,
          ...numbers,
          label("pointer", "→", -58, position * LINE),
          { id: "register", kind: "box", x: 240, y: middle - 50, width: 64, text: String(value), note: "register", state: states.register },
          rowLabel("memory-name", "memory", 216, middle + 40),
          ...row(
            cells.map((cell, index) => ({ id: "cell" + index, text: String(cell) })),
            { x: 240, y: middle + 40, states: states.memory ?? {}, notes: (index) => index + (notes[index] === undefined ? "" : " " + notes[index]) },
          ),
          ...(output.length === 0 ? [] : [label("output", "output: " + output.join(" "), 340 + SLOT, middle - 50)]),
        ]);
      };
      show("The processor begins at position 0.");
      for (let steps = 0; steps < 60; steps += 1) {
        const [name, number = 0] = program[position] as Instruction;
        if (name === "stop") {
          show("stop: the program is finished.");
          break;
        }
        const at = position;
        let caption = "";
        let states: { memory?: Record<number, State>; register?: State } = { register: "done" };
        let next = position + 1;
        if (name === "set") {
          value = number;
          caption = "The register becomes " + number + ".";
        } else if (name === "load") {
          value = cells[number] as number;
          caption = "Copy the " + value + " from address " + number + " into the register.";
          states = { register: "done", memory: { [number]: "compare" } };
        } else if (name === "store") {
          cells[number] = value;
          caption = "Copy the " + value + " from the register to address " + number + ".";
          states = { register: "compare", memory: { [number]: "done" } };
        } else if (name === "add" || name === "subtract") {
          const other = cells[number] as number;
          const before = value;
          value = name === "add" ? value + other : value - other;
          caption = before + (name === "add" ? " + " : " - ") + other + " = " + value + ". The result goes into the register.";
          states = { register: "done", memory: { [number]: "compare" } };
        } else if (name === "print") {
          output.push(value);
          caption = "The register contains " + value + ". Add it to the output.";
          states = { register: "compare" };
        } else if (name === "jump") {
          next = number;
          caption = "Go on at position " + number + ".";
          states = {};
        } else {
          const jumps = value === 0;
          next = jumps ? number : next;
          caption = "The register is " + value + ", so " + (jumps ? "jump to position " + number + "." : "just go on.");
          states = { register: "compare" };
        }
        position = at;
        show(caption, states);
        position = next;
      }
      return scene.frames;
    },
  };
}

const move = computer("Numbers on the move", [["set", 7], ["store", 2], ["load", 0], ["print"], ["stop"]], [5, 6, 0], []);
const calculate = computer("c = a + b", [["load", 0], ["add", 1], ["store", 2], ["stop"]], [30, 12, 0], ["a", "b", "c"]);
const jump = computer("Count down to zero", [["jump_if_zero", 4], ["print"], ["subtract", 0], ["jump", 0], ["stop"]], [1], [], { value: 3 });
const run = computer("Fetch, execute, go on", [["load", 0], ["subtract", 1], ["jump_if_zero", 5], ["set", 0], ["stop"], ["set", 1], ["print"], ["stop"]], [8, 8], []);
const multiply = computer(
  "3 · 4 as a loop",
  [["load", 0], ["jump_if_zero", 8], ["subtract", 3], ["store", 0], ["load", 2], ["add", 1], ["store", 2], ["jump", 0], ["stop"]],
  [3, 4, 0, 1],
  ["a", "b", "result"],
);

const labels: Animation = {
  title: "Count the instructions, and write down the labels",
  frames() {
    const scene = new Recorder();
    const lines = ["again:", "load 0", "jump_if_zero end", "subtract 3", "store 0", "jump again", "end:", "stop"];
    const found: string[] = [];
    let position = 0;
    const show = (caption: string, current: number, numbers: ReadonlyMap<number, number>): void =>
      scene.step(caption, [
        ...lines.map((text, index): Shape => {
          const isLabel = text.endsWith(":");
          const state: State | undefined = index === current ? (isLabel ? "compare" : "focus") : undefined;
          return { id: "line" + index, kind: "box", x: isLabel ? 60 : 90, y: index * 28, width: 150, height: 24, text, state };
        }),
        ...[...numbers].map(([line, number]) => label("number" + line, String(number), -10, line * 28)),
        label("count", "next position: " + position, 280, 20),
        ...found.map((text, index): Shape => ({ id: "found" + index, kind: "box", x: 280, y: 70 + index * 40, width: 110, height: 30, text, state: "done" })),
      ]);
    const numbers = new Map<number, number>();
    show("No line has been read yet. The first instruction gets the position 0.", -1, numbers);
    lines.forEach((text, index) => {
      if (text.endsWith(":")) {
        const name = text.slice(0, -1);
        found.push(name + " = " + position);
        show("A label. It means the position of the next instruction, " + position + ".", index, numbers);
      } else {
        numbers.set(index, position);
        position += 1;
        show("An instruction. It has the position " + (position - 1) + ".", index, numbers);
      }
    });
    return scene.frames;
  },
};

const decode: Animation = {
  title: "One number, two meanings",
  frames() {
    const scene = new Recorder();
    const names = ["stop", "set", "load", "store", "print", "add"];
    const table = (current = -1): Shape[] =>
      names.map((name, index): Shape => ({ id: "name" + index, kind: "box", x: index * 70, y: 130, width: 62, height: 30, text: name, note: String(index), state: index === current ? "done" : undefined }));
    for (const [code, number] of [
      [307, 7],
      [512, 12],
    ] as const) {
      const operation = Math.floor(code / 100);
      const whole: Shape = { id: "code" + code, kind: "box", x: 175, y: 0, width: 80, text: String(code), state: "focus" };
      const parts: Shape[] = [
        { id: "operation" + code, kind: "box", x: 130, y: 62, width: 60, text: String(operation), note: "code / 100", noteBeside: false, state: "compare" },
        { id: "rest" + code, kind: "box", x: 230, y: 62, width: 60, text: String(number), note: "remainder", state: "compare" },
      ];
      scene.step("The processor finds the number " + code + " in the memory.", [whole, ...table()]);
      scene.step("Divide it by 100: the result is " + operation + ", and the remainder is " + number + ".", [whole, ...parts, ...table()]);
      scene.step("Number " + operation + " is " + names[operation] + ". So the instruction is “" + names[operation] + " " + number + "”.", [whole, ...parts, ...table(operation)]);
    }
    return scene.frames;
  },
};

export const computerAnimations: Record<string, Animation> = {
  "computer-move": move,
  "computer-calculate": calculate,
  "computer-jump": jump,
  "computer-run": run,
  "computer-multiply": multiply,
  "computer-labels": labels,
  "computer-decode": decode,
};
