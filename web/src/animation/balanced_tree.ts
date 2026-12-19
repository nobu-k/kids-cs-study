/** Animations for the topic "Balanced tree". */
import type { BinaryNode } from "./layout.js";
import type { Animation, State } from "./scene.js";
import { TreeScene } from "./search_tree.js";

function heightOf(node: BinaryNode | null): number {
  return node === null ? 0 : 1 + Math.max(heightOf(node.left), heightOf(node.right));
}

/** Shows the height of the tree below each node. */
class BalancedScene extends TreeScene {
  override show(caption: string, states: Record<string, State> = {}): void {
    const visit = (node: BinaryNode | null): void => {
      if (node !== null) {
        node.note = "h " + heightOf(node);
        visit(node.left);
        visit(node.right);
      }
    };
    visit(this.root);
    super.show(caption, states);
  }

  rotateRight(node: BinaryNode): BinaryNode {
    const root = node.left as BinaryNode;
    this.replace(node, root);
    node.left = root.right;
    root.right = node;
    return root;
  }

  rotateLeft(node: BinaryNode): BinaryNode {
    const root = node.right as BinaryNode;
    this.replace(node, root);
    node.right = root.left;
    root.left = node;
    return root;
  }

  /** Repairs the tree at `node` and records it. Returns whether there was something to do. */
  rebalance(node: BinaryNode): boolean {
    const difference = heightOf(node.left) - heightOf(node.right);
    if (Math.abs(difference) < 2) {
      return false;
    }
    const left = difference > 0;
    const child = (left ? node.left : node.right) as BinaryNode;
    const [side, other] = left ? ["left", "right"] : ["right", "left"];
    this.show("The " + side + " side of " + node.text + " is two levels higher than its " + other + " side. The tree has to be repaired here.", { [node.id]: "wrong", [child.id]: "compare" });
    const [outer, inner] = left ? [child.left, child.right] : [child.right, child.left];
    if (heightOf(outer) < heightOf(inner)) {
      this.show("The inner side of " + child.text + " is the higher one. So rotate " + child.text + " to the " + side + " first.", { [node.id]: "wrong", [child.id]: "focus", [(inner as BinaryNode).id]: "compare" });
      const root = left ? this.rotateLeft(child) : this.rotateRight(child);
      this.show("Now the outer side is the higher one.", { [node.id]: "wrong", [root.id]: "focus" });
    }
    const root = left ? this.rotateRight(node) : this.rotateLeft(node);
    this.show("Rotate " + node.text + " to the " + other + ": " + root.text + " comes up, and " + node.text + " goes down. The heights are right again.", { [root.id]: "done", [node.id]: "done" });
    return true;
  }
}

/** A tree from its values, inserted in this order without any rotations. */
function treeOf(values: number[]): BalancedScene {
  const scene = new BalancedScene();
  values.forEach((value) => scene.add(value));
  return scene;
}

function rotation(values: number[], right: boolean): Animation["frames"] {
  return () => {
    const scene = treeOf(values);
    const node = scene.root as BinaryNode;
    const root = (right ? node.left : node.right) as BinaryNode;
    const moving = (right ? root.right : root.left) as BinaryNode;
    const [side, other] = right ? ["left", "right"] : ["right", "left"];
    scene.show("The " + side + " side of " + node.text + " is too high. So " + root.text + " has to come up.", { [node.id]: "compare", [root.id]: "focus" });
    scene.show(moving.text + " is between " + root.text + " and " + node.text + ". It is the only part that gets another parent.", { [node.id]: "compare", [root.id]: "focus", [moving.id]: "wrong" });
    if (right) {
      scene.rotateRight(node);
    } else {
      scene.rotateLeft(node);
    }
    scene.show(root.text + " is the new root, " + node.text + " is its " + other + " child, and " + moving.text + " is the " + side + " child of " + node.text + ".", {
      [node.id]: "compare",
      [root.id]: "focus",
      [moving.id]: "done",
    });
    scene.show("All nodes are still in the same order from the left to the right. Only the levels have changed.");
    return scene.frames;
  };
}

const rotateRight: Animation = { title: "A rotation to the right", frames: rotation([8, 5, 9, 3, 6, 2], true) };
const rotateLeft: Animation = { title: "A rotation to the left", frames: rotation([3, 2, 6, 5, 8, 9], false) };

const rebalance: Animation = {
  title: "When one rotation is not enough",
  frames() {
    const simple = treeOf([8, 5, 9, 3, 6, 2]);
    simple.rebalance(simple.root as BinaryNode);
    const double = treeOf([8, 4, 9, 2, 6, 5]);
    double.show("In this tree, the higher side is inside.");
    double.rebalance(double.root as BinaryNode);
    return [...simple.frames, ...double.frames];
  },
};

const insert: Animation = {
  title: "Inserting into a balanced tree",
  numbers: { label: "Elements", initial: [1, 2, 3, 4, 5, 7, 6], count: [1, 12] },
  frames(values) {
    const scene = new BalancedScene();
    scene.show("The tree is empty.");
    for (const value of values) {
      const before = scene.pathTo(value);
      scene.add(value);
      const path = scene.pathTo(value);
      const node = path[path.length - 1] as BinaryNode;
      if (before.length === path.length) {
        scene.show(value + " is there already. Nothing changes.", { [node.id]: "done" });
        continue;
      }
      const way = Object.fromEntries(path.slice(0, -1).map((above) => [above.id, "compare" as const]));
      scene.show("Insert " + value + " at its place, as in any search tree." + (path.length > 1 ? " Then check the nodes on the way back." : ""), { ...way, [node.id]: "focus" });
      const repaired = path.slice(0, -1).reverse().some((above) => scene.rebalance(above));
      if (!repaired && path.length > 1) {
        scene.show("No node is out of balance.");
      }
    }
    return scene.frames;
  },
};

const fromSorted: Animation = {
  title: "Building a tree from sorted elements",
  frames() {
    const scene = new BalancedScene();
    const values = [1, 2, 3, 4, 5, 6, 7];
    const visit = (low: number, high: number): void => {
      if (low === high) {
        return;
      }
      const middle = (low + high) >> 1;
      const value = values[middle] as number;
      scene.add(value);
      const path = scene.pathTo(value);
      const part = values.slice(low, high).join(", ");
      scene.show(high - low === 1 ? "Only " + part + " is left in this part." : "The middle of " + part + " is " + value + ". The elements before it go to its left side, the others to its right side.", {
        [(path[path.length - 1] as BinaryNode).id]: "focus",
      });
      visit(low, middle);
      visit(middle + 1, high);
    };
    visit(0, values.length);
    scene.show("The tree is perfectly balanced, and no rotation was necessary.");
    return scene.frames;
  },
};

export const balancedTreeAnimations: Record<string, Animation> = {
  "rotate-right": rotateRight,
  "rotate-left-tree": rotateLeft,
  rebalance,
  "balanced-insert": insert,
  "from-sorted": fromSorted,
};
