/** Animations for the topic "Stack". */
import { itemsOf, pile, row, SLOT, type Item } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const CLOSING: Record<string, string> = { "(": ")", "[": "]", "{": "}" };

/** Words in a row, and a stack to the right of them. */
class StackScene extends Recorder {
  readonly stack: Item[] = [];
  /** The words that have not moved yet; `null` for those that have. */
  readonly words: Array<Item | null>;
  readonly result: Item[] = [];

  constructor(words: string[]) {
    super();
    this.words = itemsOf(words, "word");
  }

  show(caption: string, position: number, options: { word?: State; top?: State; below?: Shape[] } = {}): void {
    const { word = "focus", top, below = [] } = options;
    this.step(caption, [
      ...row(this.words, { states: { [position]: word }, notes: null }),
      ...row(this.result, { y: 110, name: "result", notes: null }),
      ...pile(this.stack, { x: this.words.length * SLOT + 60, y: 110, states: { [this.stack.length - 1]: top } }),
      ...below,
    ]);
  }
}

const bracketsMatch: Animation = {
  title: "Checking ([]{}) and ([)]",
  frames() {
    const frames = [];
    for (const text of ["([]{})", "([)]"]) {
      const scene = new StackScene([...text]);
      scene.show("Read " + text + " from the left to the right. The stack contains the closing brackets that are expected.", -1);
      let fine = true;
      for (const [index, sign] of [...text].entries()) {
        const closing = CLOSING[sign];
        if (closing !== undefined) {
          scene.stack.push({ id: "expected" + index, text: closing });
          scene.show(sign + " opens. Its partner " + closing + " must come before all others, so it goes on top.", index, { top: "focus" });
          continue;
        }
        const expected = scene.stack[scene.stack.length - 1] as Item;
        if (expected.text !== sign) {
          scene.show(sign + " closes, but " + expected.text + " is expected first. The brackets do not match.", index, { word: "wrong", top: "wrong" });
          fine = false;
          break;
        }
        scene.show(sign + " closes, and it is the one on top. Both are done.", index, { word: "done", top: "done" });
        scene.stack.pop();
      }
      if (fine) {
        scene.show("At the end the stack is empty: every bracket has found its partner.", -1);
      }
      frames.push(...scene.frames);
    }
    return frames;
  },
};

const evaluatePostfix: Animation = {
  title: "Evaluating 3 4 2 * + 5 -",
  frames() {
    const words = ["3", "4", "2", "*", "+", "5", "-"];
    const scene = new StackScene(words);
    scene.show("Read the words from the left to the right.", -1);
    words.forEach((word, index) => {
      if (word !== "*" && word !== "+" && word !== "-") {
        scene.stack.push(scene.words[index] as Item);
        scene.words[index] = null;
        scene.show(word + " is a number. Put it on the stack.", index, { top: "focus" });
        return;
      }
      const right = scene.stack.pop() as Item;
      const left = scene.stack.pop() as Item;
      const x = (words.length * SLOT) / 2;
      const place = (item: Item, offset: number): Shape => ({ id: item.id, kind: "box", x: x + offset, y: 70, text: item.text, width: 36, height: 36, state: "compare" });
      const operator: Shape = { id: "operator", kind: "text", x, y: 70, text: word };
      scene.show(word + " needs two numbers. The first one from the stack, " + right.text + ", is the right side.", index, {
        below: [place(left, -44), operator, place(right, 44)],
      });
      const [a, b] = [Number(left.text), Number(right.text)];
      const value = word === "*" ? a * b : word === "+" ? a + b : a - b;
      scene.stack.push({ id: left.id, text: String(value) });
      scene.show(left.text + " " + word + " " + right.text + " = " + value + ". Put the result on the stack.", index, { top: "done" });
    });
    scene.show("One number is left. It is the value of the expression.", -1, { top: "done" });
    return scene.frames;
  },
};

const toPostfix = (expression: string): Animation => ({
  title: "Translating " + expression,
  frames() {
    const precedence: Record<string, number> = { "(": 0, "+": 1, "-": 1, "*": 2 };
    const words = expression.split(" ");
    const scene = new StackScene(words);
    scene.show("Numbers go to the result below. Operators wait on the stack.", -1);
    const top = (): Item | undefined => scene.stack[scene.stack.length - 1];
    words.forEach((word, index) => {
      const item = scene.words[index] as Item;
      if (word === ")") {
        while (top()?.text !== "(") {
          scene.show(") sends the operators on the stack to the result.", index, { top: "compare" });
          scene.result.push(scene.stack.pop() as Item);
        }
        scene.show("Now the matching ( is on top. Both brackets are dropped.", index, { word: "wrong", top: "wrong" });
        scene.stack.pop();
        scene.words[index] = null;
        return;
      }
      if (word === "(" || word in precedence) {
        while (word !== "(" && top() !== undefined && (precedence[top()?.text as string] as number) >= (precedence[word] as number)) {
          scene.show((top() as Item).text + " has to be calculated before " + word + ". It goes to the result.", index, { top: "compare" });
          scene.result.push(scene.stack.pop() as Item);
        }
        scene.words[index] = null;
        scene.stack.push(item);
        scene.show(word === "(" ? "( waits on the stack until its partner comes." : word + " has to wait for its right side. Put it on the stack.", index, { top: "focus" });
        return;
      }
      scene.words[index] = null;
      scene.result.push(item);
      scene.show("The number " + word + " goes to the result.", index);
    });
    while (scene.stack.length > 0) {
      scene.show("All words are read. The operators that still wait go to the result.", -1, { top: "compare" });
      scene.result.push(scene.stack.pop() as Item);
    }
    scene.show("This is the expression in postfix notation.", -1);
    return scene.frames;
  },
});

const nextGreater: Animation = {
  title: "The next greater number",
  numbers: { label: "Numbers", initial: [5, 3, 2, 8, 6, 9], count: [1, 10] },
  frames(values) {
    const scene = new Recorder();
    const items = itemsOf(values);
    const answers: Array<Item | null> = values.map(() => null);
    const waiting: number[] = [];
    const show = (caption: string, states: Record<number, State>, top?: State): void =>
      scene.step(caption, [
        ...row(items, { states }),
        ...row(answers, { y: 100, name: "answer", notes: null }),
        ...pile(waiting.map((position) => ({ id: "position" + position, text: String(position) })), {
          x: items.length * SLOT + 60,
          y: 110,
          states: { [waiting.length - 1]: top },
        }),
      ]);
    show("The stack will contain the positions that still wait for their answer. The answers go to the row below.", {});
    values.forEach((value, index) => {
      for (;;) {
        const top = waiting[waiting.length - 1];
        if (top === undefined) {
          break;
        }
        if ((values[top] as number) >= value) {
          show(value + " is not greater than " + values[top] + ", which waits on top. So it is not the answer for anybody.", { [index]: "focus", [top]: "compare" }, "compare");
          break;
        }
        answers[top] = { id: "answer-of" + top, text: String(value) };
        show(value + " is the next greater number for " + values[top] + " at position " + top + ".", { [index]: "focus", [top]: "done" }, "done");
        waiting.pop();
      }
      waiting.push(index);
      show("Position " + index + " waits for its own answer.", { [index]: "focus" }, "focus");
    });
    show("The positions on the stack have no greater number after them. Their answer is None.", Object.fromEntries(waiting.map((position) => [position, "muted" as const])));
    return scene.frames;
  },
};

export const stackAnimations: Record<string, Animation> = {
  "brackets-match": bracketsMatch,
  "evaluate-postfix": evaluatePostfix,
  "simple-to-postfix": toPostfix("3 + 4 * 2 - 1"),
  "to-postfix": toPostfix("( 3 + 4 ) * 2 - 1"),
  "next-greater": nextGreater,
};
