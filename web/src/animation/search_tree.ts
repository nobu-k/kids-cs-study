/** Animations for the topic "Search tree". */
import { binaryTree, row, type BinaryNode, type Item } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

/** Shows a search tree. The nodes are ordered from the left to the right, as in the tree. */
export class TreeScene extends Recorder {
  root: BinaryNode | null = null;
  private created = 0;

  show(caption: string, states: Record<string, State> = {}, others: Shape[] = [], linkStates: Record<string, State> = {}): void {
    const { shapes, links } = binaryTree(this.root, { states, linkStates });
    this.step(caption, [...shapes, ...others], links);
  }

  create(value: number): BinaryNode {
    this.created += 1;
    return { id: "tree" + this.created, text: String(value), left: null, right: null };
  }

  /** Inserts a value without recording it. */
  add(value: number): void {
    const path = this.pathTo(value);
    const parent = path[path.length - 1];
    if (parent === undefined) {
      this.root = this.create(value);
    } else if (value < Number(parent.text)) {
      parent.left = this.create(value);
    } else if (value > Number(parent.text)) {
      parent.right = this.create(value);
    }
  }

  /** The nodes from the root to `value`, or to the place where it would be. */
  pathTo(value: number): BinaryNode[] {
    const path: BinaryNode[] = [];
    let node = this.root;
    while (node !== null) {
      path.push(node);
      if (Number(node.text) === value) {
        break;
      }
      node = value < Number(node.text) ? node.left : node.right;
    }
    return path;
  }

  /** Records the way from the root to `value` or to its place. Returns the last node. */
  walkTo(value: number): BinaryNode | null {
    const path = this.pathTo(value);
    path.forEach((node, index) => {
      const states = Object.fromEntries(path.slice(0, index).map((above) => [above.id, "compare" as const]));
      const other = Number(node.text);
      const comparison = value === other ? value + " is here." : value < other ? value + " is smaller than " + other + ". Go to the left." : value + " is greater than " + other + ". Go to the right.";
      this.show(comparison, { ...states, [node.id]: value === other ? "done" : "focus" });
    });
    return path[path.length - 1] ?? null;
  }

  /** Puts `replacement` where `node` is. */
  replace(node: BinaryNode, replacement: BinaryNode | null): void {
    const visit = (current: BinaryNode | null): void => {
      if (current === null) {
        return;
      }
      if (current.left === node) {
        current.left = replacement;
      } else if (current.right === node) {
        current.right = replacement;
      } else {
        visit(current.left);
        visit(current.right);
      }
    };
    if (this.root === node) {
      this.root = replacement;
    } else {
      visit(this.root);
    }
  }
}

function treeOf(values: number[]): TreeScene {
  const scene = new TreeScene();
  values.forEach((value) => scene.add(value));
  return scene;
}

const contains: Animation = {
  title: "Looking for 7 and for 4",
  frames() {
    const scene = treeOf([5, 2, 8, 1, 3, 7, 9]);
    scene.show("Smaller elements are on the left, greater ones on the right.");
    for (const value of [7, 4]) {
      scene.show("Is " + value + " in the tree? Begin at the root.");
      const last = scene.walkTo(value) as BinaryNode;
      if (last.text !== String(value)) {
        scene.show("There is no node here. So " + value + " is not in the tree.", { [last.id]: "wrong" });
      }
    }
    return scene.frames;
  },
};

const insert: Animation = {
  title: "Inserting elements",
  numbers: { label: "Elements", initial: [5, 2, 8, 3, 9, 7], count: [1, 10] },
  frames(values) {
    const scene = new TreeScene();
    scene.show("The tree is empty.");
    for (const value of values) {
      const last = scene.walkTo(value);
      if (last !== null && last.text === String(value)) {
        scene.show(value + " is there already. Nothing changes.", { [last.id]: "done" });
        continue;
      }
      scene.add(value);
      const path = scene.pathTo(value);
      const node = path[path.length - 1] as BinaryNode;
      scene.show(last === null ? value + " is the first element. It becomes the root." : "There is no node here. This is the place for " + value + ".", { [node.id]: "done" });
    }
    return scene.frames;
  },
};

const inOrder: Animation = {
  title: "The elements in ascending order",
  frames() {
    const scene = treeOf([5, 2, 8, 1, 3, 9]);
    const result: Item[] = [];
    const states: Record<string, State> = {};
    const show = (caption: string): void =>
      scene.show(caption, states, row(result, { y: 210, notes: null, name: "result" }));
    show("For each node: first its left side, then the node itself, then its right side.");
    const visit = (node: BinaryNode): void => {
      states[node.id] = "focus";
      show(node.left === null ? node.text + " has nothing on its left side." : "Before " + node.text + ", everything on its left side has its turn.");
      if (node.left !== null) {
        states[node.id] = "compare";
        visit(node.left);
      }
      result.push({ id: "result-" + node.text, text: node.text });
      states[node.id] = "done";
      show("Now it is the turn of " + node.text + " itself." + (node.right === null ? " Nothing is on its right side." : " Its right side comes next."));
      if (node.right !== null) {
        visit(node.right);
      }
    };
    visit(scene.root as BinaryNode);
    show("All nodes have been visited, and the elements are in ascending order.");
    return scene.frames;
  },
};

const heights: Animation = {
  title: "The same elements, different heights",
  frames() {
    const frames = [];
    for (const [values, comment] of [
      [[1, 2, 3, 4, 5], "The height is 5. This tree is nothing but a linked list."],
      [[4, 2, 5, 1, 3], "The height is 3. A search needs at most 3 steps."],
    ] as const) {
      const scene = new TreeScene();
      for (const value of values) {
        scene.add(value);
        const path = scene.pathTo(value);
        scene.show("Insert " + value + ". The order is " + values.join(", ") + ".", { [(path[path.length - 1] as BinaryNode).id]: "focus" });
      }
      scene.show(comment);
      frames.push(...scene.frames);
    }
    return frames;
  },
};

const levelOrder: Animation = {
  title: "Level by level, with a queue",
  frames() {
    const scene = treeOf([5, 2, 8, 1, 3, 9]);
    const root = scene.root as BinaryNode;
    const states: Record<string, State> = { [root.id]: "compare" };
    let queue: BinaryNode[] = [root];
    const result: Item[] = [];
    const show = (caption: string): void =>
      scene.show(caption, states, [
        { id: "queue-name", kind: "text", x: -70, y: 200, text: "queue" },
        ...row(queue.map((node) => ({ id: "queue-" + node.text, text: node.text })), { y: 200, notes: null, name: "queue", slots: false }),
        { id: "result-name", kind: "text", x: -70, y: 250, text: "result" },
        ...row(result, { y: 250, notes: null, name: "result", slots: false }),
      ]);
    show("The queue contains the root.");
    while (queue.length > 0) {
      const [node, ...others] = queue as [BinaryNode, ...BinaryNode[]];
      queue = others;
      states[node.id] = "focus";
      result.push({ id: "queue-" + node.text, text: node.text });
      show("Take " + node.text + " from the front of the queue.");
      const children = [node.left, node.right].filter((child) => child !== null);
      queue.push(...children);
      states[node.id] = "done";
      children.forEach((child) => {
        states[child.id] = "compare";
      });
      if (children.length > 0) {
        show("Its children " + children.map((child) => child.text).join(" and ") + " join the queue at the back.");
      }
    }
    show("The queue is empty. Everything has been visited, level by level.");
    return scene.frames;
  },
};

const remove: Animation = {
  title: "Removing 3, 5 and 2",
  frames() {
    const scene = treeOf([5, 2, 8, 1, 3, 9, 7, 6]);
    scene.show("Removing depends on the number of children.");
    const removed = (value: number): BinaryNode => scene.walkTo(value) as BinaryNode;
    const leaf = removed(3);
    scene.show("3 has no children. It can simply disappear.", { [leaf.id]: "wrong" });
    scene.replace(leaf, null);
    scene.show("All other nodes stay where they are.");
    const two = removed(5);
    scene.show("5 has two children. The node stays, but it needs another element.", { [two.id]: "wrong" });
    let smallest = two.right as BinaryNode;
    while (smallest.left !== null) {
      scene.show("Look for the smallest element on the right side.", { [two.id]: "wrong", [smallest.id]: "compare" });
      smallest = smallest.left;
    }
    scene.show(smallest.text + " is the smallest element on the right side. It is greater than everything on the left side.", { [two.id]: "wrong", [smallest.id]: "focus" });
    scene.replace(smallest, smallest.right);
    two.text = smallest.text;
    scene.show("It moves up. Its old node is easy to remove, because it has no left child.", { [two.id]: "done" });
    const one = removed(2);
    scene.show("2 has a single child, 1.", { [one.id]: "wrong" });
    scene.replace(one, one.left);
    scene.show("The child takes its place.", { [(one.left as BinaryNode).id]: "done" });
    return scene.frames;
  },
};

export const searchTreeAnimations: Record<string, Animation> = {
  "tree-contains": contains,
  "tree-insert": insert,
  "tree-in-order": inOrder,
  "tree-heights": heights,
  "tree-level-order": levelOrder,
  "tree-remove": remove,
};
