/** Animations for the topics "Your own language" and "A compiler". */
import { label, tree, type TreeNode } from "./layout.js";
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

export const languageAnimations: Record<string, Animation> = {
  "language-evaluate": evaluate,
  "language-execute": execute,
  "language-while": whileLoop,
  "language-call": call,
};
