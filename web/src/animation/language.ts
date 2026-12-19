/** Animations for the topics "Your own language", "A compiler" and "Garbage collection". */
import { graph, label, tree, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const LINE = 28;

/** The lines of a program. The current one is highlighted. */
export function listing(lines: readonly string[], current: number, options: { x?: number; y?: number; width?: number; name?: string; state?: State } = {}): Shape[] {
  const { x = 0, y = 0, width = 190, name = "line", state = "focus" } = options;
  return lines.map((text, index) => ({
    id: name + index,
    kind: "box",
    x,
    y: y + index * LINE,
    width,
    height: LINE - 4,
    text,
    state: index === current ? state : undefined,
  }));
}

/** Boxes with the values of variables below each other. */
function variables(name: string, values: Readonly<Record<string, number | string>>, x: number, y: number, options: { changed?: string | undefined; muted?: boolean } = {}): Shape[] {
  return [
    label(name, name, x, y - 34),
    ...Object.entries(values).map(([key, value], index): Shape => ({
      id: name + "-" + key,
      kind: "box",
      x,
      y: y + index * 34,
      width: 96,
      height: 28,
      text: key + " = " + value,
      state: options.muted === true ? "muted" : key === options.changed ? "done" : undefined,
    })),
  ];
}

const evaluate: Animation = {
  title: "The value of x * x + 1",
  numbers: { label: "x", initial: [5], count: [1, 1] },
  frames([x = 0]) {
    const scene = new Recorder();
    const leaf = (id: string, text: string): TreeNode => ({ id, text, children: [] });
    const root: TreeNode = { id: "plus", text: "+", children: [{ id: "times", text: "*", children: [leaf("x1", "x"), leaf("x2", "x")] }, leaf("one", "1")] };
    const values = new Map<string, number>();
    const show = (caption: string, current?: string): void => {
      const states = Object.fromEntries([...values.keys()].map((id) => [id, "done" as const]));
      const { shapes, links } = tree(root, { columnWidth: 80, states: current === undefined ? states : { ...states, [current]: values.has(current) ? "done" : "focus" } });
      scene.step(
        caption,
        shapes.map((shape) => (values.has(shape.id) ? { ...shape, note: "= " + values.get(shape.id) } : shape)),
        links,
      );
    };
    const visit = (node: TreeNode): number => {
      const [left, right] = node.children;
      let value = 1;
      if (left !== undefined && right !== undefined) {
        show("An operation: evaluate its left side first.", node.id);
        const a = visit(left);
        show("Now the right side of " + node.text + ".", node.id);
        const b = visit(right);
        value = node.text === "+" ? a + b : a * b;
        values.set(node.id, value);
        show("Both sides are known: " + a + " " + node.text + " " + b + " = " + value + ".", node.id);
        return value;
      }
      value = node.text === "x" ? x : 1;
      values.set(node.id, value);
      show(node.text === "x" ? "A name: look up the variable. x is " + x + "." : "A number: its value is 1.", node.id);
      return value;
    };
    show("The tree of the expression. Begin at the top.");
    const result = visit(root);
    show("The value of the whole expression is " + result + ".");
    return scene.frames;
  },
};

/** One step of a program: the line, what happens, the variables, and a printed value. */
type Step = readonly [line: number, caption: string, variables: Readonly<Record<string, number>>, options?: { changed?: string; printed?: number }];

function program(title: string, lines: readonly string[], steps: readonly Step[]): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const output: number[] = [];
      for (const [line, caption, values, { changed, printed } = {}] of steps) {
        if (printed !== undefined) {
          output.push(printed);
        }
        scene.step(caption, [...listing(lines, line), ...variables("variables", values, 200, 20, { changed }), label("output", "output: " + output.join(" "), 360, -14)]);
      }
      return scene.frames;
    },
  };
}

const execute = program(
  "One statement after the other",
  ["x = 3 + 4", "print x", "x = x * 2", "print x"],
  [
    [-1, "The program has no variables yet.", {}],
    [0, "Set: the value is 3 + 4. Store 7 under the name x.", { x: 7 }, { changed: "x" }],
    [1, "Print: evaluate x, and add 7 to the output.", { x: 7 }, { printed: 7 }],
    [2, "Set: x * 2 is 14. The old value of x is replaced.", { x: 14 }, { changed: "x" }],
    [3, "Print: add 14 to the output.", { x: 14 }, { printed: 14 }],
  ],
);

const whileLoop: Animation = {
  title: "The condition is evaluated before each round",
  numbers: { label: "x, from 0 to 5", initial: [2], count: [1, 1] },
  frames([first = 0]) {
    const start = Math.min(Math.max(first, 0), 5);
    const steps: Step[] = [[0, "The first statement: x is " + start + ".", { x: start }, { changed: "x" }]];
    for (let x = start; x > 0; x -= 1) {
      steps.push([1, "Is " + x + " > 0? Yes, so the body runs.", { x }]);
      steps.push([2, "Print " + x + ".", { x }, { printed: x }]);
      steps.push([3, "Make x smaller by 1. Then go back to the condition.", { x: x - 1 }, { changed: "x" }]);
    }
    steps.push([1, "Is 0 > 0? No, so the loop ends.", { x: 0 }]);
    steps.push([5, "The program goes on after the loop.", { x: 0 }, { printed: 99 }]);
    return program("", ["x = " + start, "while x > 0 {", "    print x", "    x = x - 1", "}", "print 99"], steps).frames([]);
  },
};

const call: Animation = {
  title: "Each call has its own variables",
  frames() {
    const scene = new Recorder();
    const lines = ["function f(n) {", "    if n == 0 { result = 1 }", "    else { result = n * f(n - 1) }", "}", "n = 7", "print f(2) + n"];
    const calls: Array<Record<string, number>> = [];
    const show = (line: number, caption: string, changed?: string, output = ""): void =>
      scene.step(caption, [
        ...listing(lines, line, { width: 240 }),
        ...calls.flatMap((values, index) => variables(index === 0 ? "outside" : "call " + index, values, 220 + index * 112, 20, { changed: index === calls.length - 1 ? changed : undefined, muted: index < calls.length - 1 })),
        ...(output === "" ? [] : [label("output", "output: " + output, 220, 130)]),
      ]);
    calls.push({});
    show(0, "The function is stored. It does not run yet.");
    calls[0] = { n: 7 };
    show(4, "n is 7.", "n");
    for (const n of [2, 1, 0]) {
      calls.push({ n });
      show(0, "f(" + n + ") is called. It gets new variables, with n = " + n + ". All others have to wait.", "n");
    }
    let result = 1;
    calls[3] = { n: 0, result };
    show(1, "n is 0, so the result is 1.", "result");
    for (const n of [1, 2]) {
      calls.pop();
      result *= n;
      calls[calls.length - 1] = { n, result };
      show(2, "The call has ended, and its variables are gone. Here, n is still " + n + ": " + n + " · " + result / n + " = " + result + ".", "result");
    }
    calls.pop();
    show(5, "Outside, n is still 7. So the program prints 2 + 7 = 9.", undefined, "9");
    return scene.frames;
  },
};

/** Runs code on the machine with a stack: the list of instructions, the stack, and the variables. */
function machine(title: string, code: ReadonlyArray<readonly [name: string, argument?: number | string]>, initial: Readonly<Record<string, number>>): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const values: Record<string, number> = { ...initial };
      const stack: Array<{ id: string; value: number }> = [];
      const output: number[] = [];
      let created = 0;
      let position = 0;
      const lines = code.map((instruction) => instruction.join(" "));
      const bottom = Math.max(code.length * LINE - 40, 120);
      const push = (value: number): void => {
        stack.push({ id: "value" + created, value });
        created += 1;
      };
      const show = (caption: string, current: number, state?: State): void =>
        scene.step(caption, [
          ...listing(lines, current, { state }),
          label("stack-name", "stack", 170, bottom + 34),
          ...stack.map(({ id, value }, index): Shape => ({ id, kind: "box", x: 170, y: bottom - index * 34, width: 60, height: 30, text: String(value), state: index === stack.length - 1 ? "done" : undefined })),
          ...(Object.keys(values).length === 0 ? [] : variables("variables", values, 280, 34)),
          ...(output.length === 0 ? [] : [label("output", "output: " + output.join(" "), 280, bottom)]),
        ]);
      show("The machine begins with an empty stack.", -1);
      for (let steps = 0; position < code.length && steps < 60; steps += 1) {
        const [name, argument = 0] = code[position] as readonly [string, (number | string)?];
        const at = position;
        position += 1;
        if (name === "push") {
          push(Number(argument));
          show("Put " + argument + " on the stack.", at);
        } else if (name === "load") {
          push(values[argument] as number);
          show("Put the value of " + argument + " on the stack.", at);
        } else if (name === "store") {
          values[argument] = (stack.pop() as { value: number }).value;
          show("Take the value from the stack, and store it in " + argument + ".", at);
        } else if (name === "print") {
          output.push((stack.pop() as { value: number }).value);
          show("Take the value from the stack, and print it.", at);
        } else if (name === "calculate") {
          const right = (stack.pop() as { value: number }).value;
          const left = (stack.pop() as { value: number }).value;
          push(argument === "+" ? left + right : argument === "-" ? left - right : left * right);
          show("Take two values, and put the result back: " + left + " " + argument + " " + right + " = " + stack[stack.length - 1]?.value + ".", at);
        } else {
          const condition = name === "skip" ? 0 : (stack.pop() as { value: number }).value;
          if (condition === 0) {
            position += Number(argument);
          }
          const what = Number(argument) < 0 ? "Go back " + -Number(argument) + " instructions." : "Skip " + argument + " instructions.";
          show(name === "skip" ? what : condition === 0 ? "The value is 0. " + what : "The value is " + condition + ", not 0: just go on.", at, "compare");
        }
      }
      show("There are no more instructions. The machine stops.", -1);
      return scene.frames;
    },
  };
}

const calculate = machine("(2 + 3) * 4 without brackets", [["push", 2], ["push", 3], ["calculate", "+"], ["push", 4], ["calculate", "*"]], {});
const compiledIf = machine("if x { print 1 } else { print 2 }", [["load", "x"], ["skip_if_zero", 3], ["push", 1], ["print"], ["skip", 2], ["push", 2], ["print"]], { x: 5 });
const compiledWhile = machine("while x { x = x - 1 }", [["load", "x"], ["skip_if_zero", 5], ["load", "x"], ["push", 1], ["calculate", "-"], ["store", "x"], ["skip", -7]], { x: 2 });

/** The tree of (2 + 3) * x. */
const leaf = (id: string, text: string): TreeNode => ({ id, text, children: [] });

const compileExpression: Animation = {
  title: "The tree of (2 + 3) * x becomes a list",
  frames() {
    const scene = new Recorder();
    const root: TreeNode = { id: "times", text: "*", children: [{ id: "plus", text: "+", children: [leaf("two", "2"), leaf("three", "3")] }, leaf("x", "x")] };
    const code: string[] = [];
    const done: string[] = [];
    const show = (caption: string, current?: string): void => {
      const states = Object.fromEntries(done.map((id) => [id, "done" as const]));
      const { shapes, links } = tree(root, { columnWidth: 80, states: current === undefined ? states : { ...states, [current]: "focus" } });
      scene.step(caption, [...shapes, ...listing(code, current === undefined ? -1 : code.length - 1, { x: 320, y: 4, width: 130 })], links);
    };
    const visit = (node: TreeNode): void => {
      const [left, right] = node.children;
      if (left === undefined || right === undefined) {
        code.push(node.text === "x" ? "load x" : "push " + node.text);
        show(node.text === "x" ? "A name becomes a load." : "A number becomes a push.", node.id);
      } else {
        show("An operation: the left side comes first.", node.id);
        visit(left);
        visit(right);
        code.push("calculate " + node.text);
        show("Both sides are done. Now their values are on the stack, so calculate.", node.id);
      }
      done.push(node.id);
    };
    show("Walk through the tree, and write down the instructions.");
    visit(root);
    show("This is the code for the whole expression.");
    return scene.frames;
  },
};

const fold: Animation = {
  title: "The compiler calculates x * (60 * 60) + (10 - 3)",
  frames() {
    const scene = new Recorder();
    const operation = (id: string, text: string, left: TreeNode, right: TreeNode): TreeNode => ({ id, text, children: [left, right] });
    const seconds = operation("b", "*", leaf("b1", "60"), leaf("b2", "60"));
    const rest = operation("d", "-", leaf("d1", "10"), leaf("d2", "3"));
    const whole = (first: TreeNode, second: TreeNode): TreeNode => operation("a", "+", operation("c", "*", leaf("x", "x"), first), second);
    const show = (caption: string, root: TreeNode, states: Record<string, State> = {}): void => {
      const { shapes, links } = tree(root, { columnWidth: 70, states });
      scene.step(caption, shapes, links);
    };
    const result = (id: string, text: string): TreeNode => ({ id, text, children: [], kind: "box", width: 60 });
    show("Look for operations between two numbers.", whole(seconds, rest));
    show("60 * 60 has two numbers.", whole(seconds, rest), { b: "focus", b1: "compare", b2: "compare" });
    show("It becomes the number 3600.", whole(result("b", "3600"), rest), { b: "done" });
    show("x * 3600 stays as it is. The compiler does not know x.", whole(result("b", "3600"), rest), { c: "wrong", x: "wrong" });
    show("10 - 3 has two numbers.", whole(result("b", "3600"), rest), { d: "focus", d1: "compare", d2: "compare" });
    show("It becomes 7. Two operations less for each run.", whole(result("b", "3600"), result("d", "7")), { d: "done" });
    return scene.frames;
  },
};

const MEMORY_PLACES = [[0, 60], [100, 0], [100, 120], [200, 60], [300, 0], [300, 120], [400, 60]] as const;

function memory(title: string, play: (show: (caption: string, options: { states?: Record<number, State>; gone?: ReadonlySet<number>; notes?: string[]; root?: boolean }) => void) => void, edges: ReadonlyArray<readonly [number, number]>, count: number): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      play((caption, { states = {}, gone = new Set(), notes, root = true }) => {
        const alive = edges.filter(([from, to]) => !gone.has(from) && !gone.has(to));
        const { shapes, links } = graph(MEMORY_PLACES.slice(0, count), alive.map(([from, to]) => ({ from, to })), { directed: true, states, ...(notes === undefined ? {} : { notes }) });
        const variable: Shape = { id: "variable", kind: "box", x: -130, y: 60, width: 74, text: "variable" };
        scene.step(
          caption,
          [variable, ...shapes.filter((shape) => ![...gone].some((node) => shape.id === (shapes[node] as Shape).id))],
          [...links, ...(root && !gone.has(0) ? [{ id: "root", from: "variable", to: (shapes[0] as Shape).id, arrow: true }] : [])],
        );
      });
      return scene.frames;
    },
  };
}

const MARK_EDGES = [[0, 1], [0, 2], [2, 3], [4, 3], [5, 6], [6, 5], [4, 6]] as const;

const mark = memory(
  "Follow the references, beginning at the variable",
  (show) => {
    const marked: number[] = [];
    const states = (current?: number): Record<number, State> => ({ ...Object.fromEntries(marked.map((node) => [node, "done" as const])), ...(current === undefined ? {} : { [current]: "focus" as const }) });
    show("Which objects does the program still need?", {});
    for (const [node, caption] of [
      [0, "The variable refers to 0. Mark it."],
      [2, "0 refers to 1 and 2. Go to 2, and mark it."],
      [3, "2 refers to 3. Mark it."],
      [1, "1 is still left. Mark it."],
    ] as const) {
      show(caption, { states: states(node) });
      marked.push(node);
    }
    const garbage = { 4: "wrong", 5: "wrong", 6: "wrong" } as const;
    show("No path leads to 4, 5 and 6, although some of them refer to each other. They are garbage.", { states: { ...states(), ...garbage } });
    show("Sweep: everything without a mark is removed.", { states: states(), gone: new Set([4, 5, 6]) });
  },
  MARK_EDGES,
  7,
);

const count = memory(
  "The last reference disappears",
  (show) => {
    const counts = (zero: number, one: number, two: number, three: number, four: number): string[] => [zero, one, two, three, four].map(String);
    show("Below each object is the number of references to it.", { notes: counts(1, 1, 1, 2, 1) });
    show("The variable lets go of 0. Its count becomes 0.", { notes: counts(0, 1, 1, 2, 1), root: false, states: { 0: "wrong" } });
    show("So 0 is removed, and its references to 1 and 2 disappear.", { notes: counts(0, 0, 0, 2, 1), gone: new Set([0]), states: { 1: "wrong", 2: "wrong" } });
    show("1 and 2 are removed, too. 2 had a reference to 3.", { notes: counts(0, 0, 0, 1, 1), gone: new Set([0, 1, 2]), states: { 3: "compare" } });
    show("3 stays. Object 4 still needs it.", { notes: counts(0, 0, 0, 1, 1), gone: new Set([0, 1, 2]), states: { 3: "done" } });
  },
  [[0, 1], [0, 2], [2, 3], [4, 3]],
  5,
);

export const languageAnimations: Record<string, Animation> = {
  "language-evaluate": evaluate,
  "language-execute": execute,
  "language-while": whileLoop,
  "language-call": call,
  "compiler-calculate": calculate,
  "compiler-expression": compileExpression,
  "compiler-if": compiledIf,
  "compiler-while": compiledWhile,
  "compiler-fold": fold,
  "garbage-mark": mark,
  "garbage-count": count,
};
