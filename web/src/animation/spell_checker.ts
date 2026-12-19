/** Animations for the topic "Spell checker". */
import type { Animation, Shape, State } from "./scene.js";
import { TrieScene, type Letter } from "./trie.js";

const TYPED = "tan";
const LIMIT = 1;

function nextRow(previous: number[], letter: string): number[] {
  const row = [(previous[0] as number) + 1];
  [...TYPED].forEach((typed, index) => {
    const diagonal = previous[index] as number;
    row.push(typed === letter ? diagonal : 1 + Math.min(diagonal, previous[index + 1] as number, row[index] as number));
  });
  return row;
}

/** Draws a row of the edit table above the trie. */
function drawRow(letters: string, row: number[]): Shape[] {
  const x = (index: number): number => index * 36;
  return [
    { id: "row-name", kind: "text", x: -52, y: -80, text: letters === "" ? "(start)" : letters },
    ...[...TYPED].map((letter, index): Shape => ({ id: "typed" + index, kind: "text", x: x(index + 1), y: -108, text: letter })),
    ...row.map((entry, index): Shape => ({
      id: "entry" + index,
      kind: "box",
      x: x(index),
      y: -80,
      text: String(entry),
      width: 32,
      height: 30,
      state: entry <= LIMIT ? "done" : "muted",
    })),
  ];
}

const similarWords: Animation = {
  title: "Words with a distance of at most 1 to tan",
  frames() {
    const scene = new TrieScene(["in", "tan", "tea", "ten", "to", "upon"]);
    const states: Record<string, State> = {};
    const found: string[] = [];
    const visit = (node: Letter, row: number[]): void => {
      const show = (caption: string, state: State): void =>
        scene.show(caption, { ...states, [node.path]: state }, drawRow(node.path, row));
      const last = row[row.length - 1] as number;
      show(node.path === "" ? "Start at the root with the first row. Numbers up to 1 are green." : "Go to " + node.path + " and calculate its row.", "focus");
      if (node.isWord) {
        if (last <= LIMIT) {
          found.push(node.path);
          states[node.path] = "done";
          show(node.path + " is a word, and its distance is the last entry, " + last + ". Found!", "done");
        } else {
          show(node.path + " is a word, but its distance is the last entry, " + last + ". That is too much.", "focus");
        }
      }
      if (node.children.size === 0) {
        return;
      }
      if (Math.min(...row) > LIMIT) {
        states[node.path] = "wrong";
        show("All numbers are larger than 1. No word below can be similar enough, so skip this branch.", "wrong");
        return;
      }
      states[node.path] ??= "compare";
      for (const letter of [...node.children.keys()].sort()) {
        visit(node.children.get(letter) as Letter, nextRow(row, letter));
      }
    };
    visit(scene.root, [0, 1, 2, 3]);
    scene.show("The similar words are " + found.join(" and ") + ".", Object.fromEntries(found.map((word) => [word, "done" as const])));
    return scene.frames;
  },
};

export const spellCheckerAnimations: Record<string, Animation> = {
  "similar-words": similarWords,
};
