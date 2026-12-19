/** Animations for the topic "Calculator". */
import { binaryTree, type BinaryNode } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

function operation(id: string, left: BinaryNode, operator: string, right: BinaryNode): BinaryNode {
  return { id, text: operator, left, right };
}

function leaf(id: string, text: string): BinaryNode {
  return { id, text, left: null, right: null };
}

const evaluate: Animation = {
  title: "Calculating 2 * (3 + 4) - 10 / 5",
  frames() {
    const scene = new Recorder();
    const product = operation("product", leaf("2", "2"), "*", operation("sum", leaf("3", "3"), "+", leaf("4", "4")));
    const root = operation("root", product, "-", operation("quotient", leaf("10", "10"), "/", leaf("5", "5")));
    const states: Record<string, State> = {};
    const show = (caption: string): void => {
      const { shapes, links } = binaryTree(root, { states });
      scene.step(caption, shapes, links);
    };
    show("To evaluate the tree, evaluate its root.");
    const visit = (node: BinaryNode): number => {
      if (node.left === null || node.right === null) {
        states[node.id] = "done";
        show(node.text + " is a number. Its value is " + node.text + ".");
        return Number(node.text);
      }
      states[node.id] = "compare";
      show("An operation with " + node.text + ". First evaluate its left side, then its right side.");
      const [left, right] = [visit(node.left), visit(node.right)];
      const result = node.text === "+" ? left + right : node.text === "-" ? left - right : node.text === "*" ? left * right : left / right;
      const operator = node.text;
      node.text = String(result);
      node.left = node.right = null;
      states[node.id] = "done";
      show("Both sides are known: " + left + " " + operator + " " + right + " = " + result + ".");
      return result;
    };
    visit(root);
    show("The value of the root is the result.");
    return scene.frames;
  },
};

const parse: Animation = {
  title: "Parsing 2 + 3 * 4 - 5",
  frames() {
    const scene = new Recorder();
    const words = ["2", "+", "3", "*", "4", "-", "5"];
    let next = 0;
    let created = 0;
    /** The trees that are finished, and the functions that are still working. */
    const trees: BinaryNode[] = [];
    const calls: string[] = [];
    const show = (caption: string, focus?: string): void => {
      const shapes: Shape[] = words.map((word, index) => ({
        id: "word" + index,
        kind: "box",
        x: index * 40,
        y: 0,
        text: word,
        width: 34,
        height: 34,
        state: index < next ? "muted" : index === next ? "compare" : undefined,
      }));
      calls.forEach((call, depth) => shapes.push({ id: "call" + depth, kind: "text", x: 400, y: depth * 24, text: call }));
      let x = 0;
      const links = [];
      for (const root of trees) {
        const drawn = binaryTree(root, { x, y: 80, states: focus === undefined ? {} : { [focus]: "focus" } });
        shapes.push(...drawn.shapes);
        links.push(...drawn.links);
        x += drawn.shapes.length * 42 + 30;
      }
      scene.step(caption, shapes, links);
    };
    const factor = (): void => {
      calls.push("parse_factor");
      const word = words[next] as string;
      next += 1;
      created += 1;
      trees.push(leaf("node" + created, word));
      show("parse_factor takes the number " + word + " and returns a node.", "node" + created);
      calls.pop();
    };
    const level = (name: string, operators: string[], part: () => void, kind: string): void => {
      calls.push(name);
      show(name + " begins. It needs a " + kind + " first.");
      part();
      for (;;) {
        const word = words[next];
        if (word === undefined || !operators.includes(word)) {
          show(
            (word === undefined ? "No word is left" : "The next word is " + word + ", which is not for " + name) + ". Its tree is finished.",
          );
          break;
        }
        next += 1;
        show(name + " takes the " + word + ". Now it needs another " + kind + ".");
        part();
        const right = trees.pop() as BinaryNode;
        const left = trees.pop() as BinaryNode;
        created += 1;
        trees.push(operation("node" + created, left, word, right));
        show("The tree so far becomes the left side of " + word + ", and the new " + kind + " the right side.", "node" + created);
      }
      calls.pop();
    };
    show("The words wait in a list. The names on the right are the functions that are working.");
    level("parse_sum", ["+", "-"], () => level("parse_product", ["*", "/"], factor, "factor"), "product");
    show("The tree is complete. The product is deeper than the sums, so it is calculated first.");
    return scene.frames;
  },
};

export const calculatorAnimations: Record<string, Animation> = {
  evaluate,
  parse,
};
