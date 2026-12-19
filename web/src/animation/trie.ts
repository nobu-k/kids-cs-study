/** Animations for the topic "Trie". */
import { tree, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

export interface Letter {
  /** The letters on the way to the node. */
  path: string;
  isWord: boolean;
  children: Map<string, Letter>;
}

export class TrieScene extends Recorder {
  readonly root: Letter = { path: "", isWord: false, children: new Map() };

  constructor(words: string[]) {
    super();
    for (const word of words) {
      let node = this.root;
      for (const letter of word) {
        node = this.childOf(node, letter);
      }
      node.isWord = true;
    }
  }

  childOf(node: Letter, letter: string): Letter {
    let child = node.children.get(letter);
    if (child === undefined) {
      child = { path: node.path + letter, isWord: false, children: new Map() };
      node.children.set(letter, child);
    }
    return child;
  }

  /** Records the tree. The states belong to the letters on the way to a node. */
  show(caption: string, states: Record<string, State> = {}, others: Shape[] = []): void {
    const convert = (node: Letter): TreeNode => ({
      id: "node-" + node.path,
      text: node.path === "" ? "•" : (node.path[node.path.length - 1] as string),
      children: [...node.children.entries()].sort(([a], [b]) => (a < b ? -1 : 1)).map(([, child]) => convert(child)),
      note: node.isWord ? "*" : undefined,
    });
    const nodeStates = Object.fromEntries(Object.entries(states).map(([path, state]) => ["node-" + path, state]));
    const { shapes, links } = tree(convert(this.root), { states: nodeStates, columnWidth: 56 });
    this.step(caption, [...shapes, ...others], links);
  }
}

/** All beginnings of a text, from the empty one to the text itself, with the same state. */
function beginnings(text: string, state: State): Record<string, State> {
  return Object.fromEntries(Array.from({ length: text.length + 1 }, (_, length) => [text.slice(0, length), state]));
}

const insert: Animation = {
  title: "Inserting in, to, tea, ten and team",
  frames() {
    const scene = new TrieScene([]);
    scene.show("An empty trie has only a root. It stands for no letters at all.");
    for (const word of ["in", "to", "tea", "ten", "team"]) {
      let node = scene.root;
      scene.show("Insert " + word + ". Start at the root.", { "": "focus" });
      for (const letter of word) {
        const exists = node.children.has(letter);
        node = scene.childOf(node, letter);
        scene.show(
          exists ? "There is a child for " + letter + " already. Go there." : "There is no child for " + letter + ". Create one and go there.",
          { ...beginnings(node.path.slice(0, -1), "compare"), [node.path]: "focus" },
        );
      }
      node.isWord = true;
      scene.show("The word " + word + " ends here. Mark the node with a star.", { [node.path]: "done" });
    }
    return scene.frames;
  },
};

function walk(scene: TrieScene, text: string, question: string): Letter | null {
  let node = scene.root;
  scene.show(question + " Start at the root.", { "": "focus" });
  for (const letter of text) {
    const child = node.children.get(letter);
    if (child === undefined) {
      scene.show("There is no child for " + letter + ".", { ...beginnings(node.path, "compare"), [node.path]: "wrong" });
      return null;
    }
    node = child;
    scene.show("Follow the letter " + letter + ".", { ...beginnings(node.path.slice(0, -1), "compare"), [node.path]: "focus" });
  }
  return node;
}

const contains: Animation = {
  title: "Looking for words",
  frames() {
    const scene = new TrieScene(["in", "tea", "ten", "to"]);
    scene.show("This trie contains in, tea, ten and to. A star marks the end of a word.");
    for (const word of ["ten", "te", "tip"]) {
      const node = walk(scene, word, "Is " + word + " a word?");
      if (node === null) {
        scene.show("So " + word + " is not in the trie.");
      } else if (node.isWord) {
        scene.show("This node has a star. Yes, " + word + " is a word.", { [word]: "done" });
      } else {
        scene.show("This node has no star. " + word + " is only the beginning of other words.", { [word]: "wrong" });
      }
    }
    return scene.frames;
  },
};

const complete: Animation = {
  title: "Completing te",
  frames() {
    const scene = new TrieScene(["in", "tea", "team", "ten", "to", "up"]);
    const start = walk(scene, "te", "Which words begin with te?") as Letter;
    const found: string[] = [];
    const collect = (node: Letter): void => {
      const states = { ...beginnings("te", "compare"), ...Object.fromEntries(found.map((word) => [word, "done" as const])) };
      if (node.isWord) {
        found.push(node.path);
        scene.show("There is a star, so " + node.path + " is a word. Found so far: " + found.join(", ") + ".", { ...states, [node.path]: "focus" });
      } else {
        scene.show(node.path + " has no star. Look at its children.", { ...states, [node.path]: "focus" });
      }
      for (const letter of [...node.children.keys()].sort()) {
        collect(node.children.get(letter) as Letter);
      }
    };
    collect(start);
    scene.show("Done: " + found.join(", ") + ". The other parts of the tree were never visited.", Object.fromEntries(found.map((word) => [word, "done" as const])));
    return scene.frames;
  },
};

const remove: Animation = {
  title: "Removing words",
  frames() {
    const scene = new TrieScene(["in", "tea", "team", "to"]);
    scene.show("This trie contains in, tea, team and to.");
    for (const word of ["tea", "team"]) {
      const node = walk(scene, word, "Remove " + word + ".") as Letter;
      node.isWord = false;
      scene.show("The word ends here. Take the star away.", { [word]: "focus" });
      for (let length = word.length; length > 0; length -= 1) {
        const path = word.slice(0, length);
        let parent = scene.root;
        for (const letter of path.slice(0, -1)) {
          parent = parent.children.get(letter) as Letter;
        }
        const child = parent.children.get(path[length - 1] as string) as Letter;
        if (child.isWord || child.children.size > 0) {
          scene.show("The node for " + path + " is still needed. So the nodes above it are, too.", { [path]: "done" });
          break;
        }
        scene.show("The node for " + path + " has no star and no children. Nobody needs it.", { [path]: "wrong" });
        parent.children.delete(path[length - 1] as string);
        scene.show("Delete it, and look at the node above.", length > 1 ? { [path.slice(0, -1)]: "focus" } : {});
      }
    }
    return scene.frames;
  },
};

export const trieAnimations: Record<string, Animation> = {
  "trie-insert": insert,
  "trie-contains": contains,
  "trie-complete": complete,
  "trie-remove": remove,
};
