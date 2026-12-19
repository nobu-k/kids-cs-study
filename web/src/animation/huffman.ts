/** Animations for the topic "File compression". */
import { label, tree, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

interface CodeTree {
  id: string;
  count: number;
  letter: string;
  children: CodeTree[];
}

const COUNTS: ReadonlyArray<readonly [string, number]> = [["a", 5], ["b", 2], ["c", 1], ["d", 1], ["r", 2]];
const COLUMN = 58;

function leavesOf(node: CodeTree): number {
  return node.children.length === 0 ? 1 : node.children.reduce((sum, child) => sum + leavesOf(child), 0);
}

/** Draws trees side by side. The roots are in the first line. */
function drawTrees(trees: CodeTree[], states: Record<string, State> = {}, linkStates: Record<string, State> = {}): { shapes: Shape[]; links: Link[] } {
  const convert = (node: CodeTree, edge?: string): TreeNode => ({
    id: node.id,
    text: node.letter === "" ? String(node.count) : node.letter + ":" + node.count,
    kind: node.letter === "" ? "circle" : "box",
    width: node.letter === "" ? 36 : 44,
    edge,
    children: node.children.map((child, side) => convert(child, String(side))),
  });
  const shapes: Shape[] = [];
  const links: Link[] = [];
  let x = 0;
  for (const one of trees) {
    const drawn = tree(convert(one), { x, states, linkStates, columnWidth: COLUMN });
    shapes.push(...drawn.shapes);
    links.push(...drawn.links);
    x += leavesOf(one) * COLUMN + 14;
  }
  return { shapes, links };
}

function leaves(): CodeTree[] {
  return COUNTS.map(([letter, count]) => ({ id: "letter-" + letter, count, letter, children: [] }));
}

/** Unites the two smallest trees until one is left. Calls `step` before and after each time. */
function unite(step: (caption: string, trees: CodeTree[], states?: Record<string, State>) => void): CodeTree {
  const numbered = leaves().map((node, number) => ({ node, number }));
  const sorted = (): CodeTree[] => numbered.sort((a, b) => a.node.count - b.node.count || a.number - b.number).map(({ node }) => node);
  step("The letters of abracadabra, and how often they occur.", numbered.map(({ node }) => node));
  step("The heap hands out the tree with the smallest number first. Here they are in this order.", sorted());
  let number = numbered.length;
  while (numbered.length > 1) {
    const [left, right] = sorted() as [CodeTree, CodeTree];
    step("Take the two smallest ones: " + left.count + " and " + right.count + ".", sorted(), { [left.id]: "compare", [right.id]: "compare" });
    const united: CodeTree = { id: "branch-" + number, count: left.count + right.count, letter: "", children: [left, right] };
    numbered.splice(0, 2, { node: united, number });
    number += 1;
    step("Unite them. The new tree has the number " + left.count + " + " + right.count + " = " + united.count + ".", [...sorted()], { [united.id]: "focus" });
  }
  return (numbered[0] as { node: CodeTree }).node;
}

const build: Animation = {
  title: "Building the tree for abracadabra",
  frames() {
    const scene = new Recorder();
    const root = unite((caption, trees, states) => {
      const { shapes, links } = drawTrees(trees, states);
      scene.step(caption, shapes, links);
    });
    const { shapes, links } = drawTrees([root]);
    scene.step("One tree is left. Its root counts all 11 letters.", shapes, links);
    const visit = (node: CodeTree, way: string, path: string[]): void => {
      if (node.letter !== "") {
        const drawn = drawTrees([root], { [node.id]: "done" }, Object.fromEntries(path.map((id) => [id, "done" as const])));
        scene.step("The way to " + node.letter + " is " + [...way].join(", ") + ". So its code is " + way + ".", drawn.shapes, drawn.links);
      }
      node.children.forEach((child, side) => visit(child, way + side, [...path, child.id]));
    };
    visit(root, "", []);
    return scene.frames;
  },
};

const decode: Animation = {
  title: "Decoding 0110111",
  frames() {
    const scene = new Recorder();
    const root = unite(() => undefined);
    const bits = "0110111";
    let text = "";
    const show = (caption: string, position: number, states: Record<string, State>, path: string[]): void => {
      const { shapes, links } = drawTrees([root], states, Object.fromEntries(path.map((id) => [id, "focus" as const])));
      const cells = [...bits].map((bit, index): Shape => ({
        id: "bit" + index,
        kind: "box",
        x: index * 30,
        y: -80,
        text: bit,
        width: 26,
        height: 30,
        state: index === position ? "focus" : index < position ? "muted" : undefined,
      }));
      scene.step(caption, [...shapes, ...cells, label("text", "text: " + (text === "" ? "-" : text), 290, -80)], links);
    };
    show("Start at the root. 0 means left, 1 means right.", -1, { [root.id]: "focus" }, []);
    let node = root;
    let path: string[] = [];
    [...bits].forEach((bit, position) => {
      node = node.children[Number(bit)] as CodeTree;
      path.push(node.id);
      if (node.letter === "") {
        show(bit + ": go to the " + (bit === "0" ? "left." : "right."), position, { [node.id]: "focus" }, path);
      } else {
        text += node.letter;
        show(bit + ": go to the " + (bit === "0" ? "left" : "right") + ". This is a leaf. Write " + node.letter + ", and start at the root again.", position, { [node.id]: "done" }, path);
        node = root;
        path = [];
      }
    });
    show("All bits are read. The text begins with " + text + ".", bits.length, {}, []);
    return scene.frames;
  },
};

export const huffmanAnimations: Record<string, Animation> = {
  "huffman-tree": build,
  "huffman-decode": decode,
};
