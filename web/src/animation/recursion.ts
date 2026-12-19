/** Animations for the topic "Recursion". */
import { tree, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const digitSum: Animation = {
  title: "Each call waits for the next one",
  frames() {
    const scene = new Recorder();
    interface Call {
      n: number;
      note: string;
      state: State | undefined;
    }
    const calls: Call[] = [];
    const show = (caption: string): void => {
      scene.step(
        caption,
        calls.map(
          (call, index): Shape => ({
            id: "call" + index,
            kind: "box",
            x: 0,
            y: -index * 40,
            text: "digit_sum(" + call.n + ")",
            width: 156,
            height: 34,
            state: call.state,
            note: call.note,
            noteBeside: true,
          }),
        ),
      );
    };
    const call = (n: number): number => {
      const waiting = calls[calls.length - 1];
      if (waiting !== undefined) {
        waiting.state = "muted";
        waiting.note = "waits, and then adds " + (waiting.n % 10);
      }
      calls.push({ n, note: "", state: "focus" });
      const top = calls[calls.length - 1] as Call;
      let result = n;
      if (n < 10) {
        show(n + " has one digit. This is the easy case.");
        top.note = "returns " + n;
        top.state = "done";
        show("It returns " + n + " without another call. Now the waiting calls can continue, the last one first.");
      } else {
        show("What is the digit sum of " + n + "? It is the one of " + Math.floor(n / 10) + ", plus " + (n % 10) + ".");
        const rest = call(Math.floor(n / 10));
        calls.pop();
        result = rest + (n % 10);
        top.state = "done";
        top.note = rest + " + " + (n % 10) + " = " + result;
        show("digit_sum(" + n + ") gets " + rest + ", adds " + (n % 10) + ", and returns " + result + ".");
      }
      return result;
    };
    const result = call(4825);
    show("The first call has ended as the last one. The digit sum is " + result + ".");
    return scene.frames;
  },
};

/** The nodes of a tree that are visible, at the places that they have in the complete tree. */
function showTree(scene: Recorder, caption: string, root: TreeNode, visible: ReadonlySet<string>, states: Record<string, State | undefined>): void {
  const { shapes, links } = tree(root, { states, columnWidth: 92 });
  scene.step(
    caption,
    shapes.filter((shape) => visible.has(shape.id)),
    links.filter((link) => visible.has(link.to)),
  );
}

function listText(items: readonly number[]): string {
  return "[" + items.join(", ") + "]";
}

const subsets: Animation = {
  title: "Each element doubles the number of choices",
  frames() {
    const items = [1, 2, 3];
    const levels: TreeNode[][] = [];
    const build = (chosen: number[], depth: number): TreeNode => {
      const node: TreeNode = { id: "chosen" + depth + "-" + chosen.join("-"), text: listText(chosen), kind: "box", width: 80, children: [] };
      (levels[depth] ??= []).push(node);
      const item = items[depth];
      if (item !== undefined) {
        node.children = [
          build(chosen, depth + 1),
          { ...build([...chosen, item], depth + 1), edge: "+" + item },
        ];
      }
      return node;
    };
    const root = build([], 0);
    const scene = new Recorder();
    const visible = new Set<string>();
    levels.forEach((nodes, depth) => {
      nodes.forEach((node) => visible.add(node.id));
      const states = Object.fromEntries(nodes.map((node) => [node.id, "focus" as const]));
      const caption =
        depth === 0
          ? "Choose some of 1, 2 and 3. At first, nothing is chosen."
          : "Take " + items[depth - 1] + " or leave it: " + nodes.length / 2 + (depth === 1 ? " choice becomes " : " choices become ") + nodes.length + ".";
      showTree(scene, caption, root, visible, states);
    });
    const leaves = levels[items.length] as TreeNode[];
    showTree(
      scene,
      "All elements have been decided. The last row shows all " + leaves.length + " subsets.",
      root,
      visible,
      Object.fromEntries(leaves.map((node) => [node.id, "done" as const])),
    );
    return scene.frames;
  },
};

const permutations: Animation = {
  title: "Each element can be the next one",
  frames() {
    const items = [1, 2, 3];
    const build = (line: number[]): TreeNode => ({
      id: "line" + line.join("-"),
      text: items.map((_, index) => line[index] ?? "·").join(" "),
      kind: "box",
      width: 78,
      children: items.filter((item) => !line.includes(item)).map((item) => build([...line, item])),
    });
    const root = build([]);
    const scene = new Recorder();
    const visible = new Set<string>();
    const done: Record<string, State | undefined> = {};
    let found = 0;
    const visit = (node: TreeNode, path: string[], line: number[]): void => {
      visible.add(node.id);
      const states = { ...done, ...Object.fromEntries(path.map((id) => [id, "compare" as const])) };
      const left = items.filter((item) => !line.includes(item));
      if (left.length === 0) {
        found += 1;
        done[node.id] = "done";
        showTree(scene, listText(line) + " is complete. This is order number " + found + ".", root, visible, { ...states, [node.id]: "done" });
        return;
      }
      const next = left.length === 1 ? "Only " + left[0] + " is left." : left.join(", ").replace(/, (\d)$/, " or $1") + " can be next.";
      const caption = line.length === 0 ? "Nobody has a place yet. " + next : listText(line) + " is the beginning. " + next;
      showTree(scene, caption, root, visible, { ...states, [node.id]: "focus" });
      for (const child of node.children) {
        visit(child, [...path, node.id], [...line, ...left.filter((item) => child.id.endsWith(String(item)))]);
      }
    };
    visit(root, [], []);
    showTree(scene, "Three elements can be first, then two are left, then one: 3 · 2 · 1 = " + found + " orders.", root, visible, done);
    return scene.frames;
  },
};

export const recursionAnimations = {
  "recursion-digit-sum": digitSum,
  "recursion-subsets": subsets,
  "recursion-permutations": permutations,
};
