/** Animations for the topic "A tiny language model". */
import { label, rowLabel } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

/** Words side by side. */
function words(texts: readonly string[], y: number, stateOf: (index: number) => State | undefined, name = "word"): Shape[] {
  let x = 0;
  return texts.map((text, index) => {
    const width = Math.max(text.length * 10 + 16, 30);
    const shape: Shape = { id: name + index, kind: "box", x: x + width / 2, y, width, height: 32, text, state: stateOf(index) };
    x += width + 6;
    return shape;
  });
}

const followers: Animation = {
  title: "Which word follows which?",
  frames() {
    const scene = new Recorder();
    const text = "the fox likes the river . the fox sleeps .".split(" ");
    const counts = new Map<string, Map<string, number>>();
    const show = (caption: string, current = -1): void => {
      const changed = text[current];
      scene.step(caption, [
        ...words(text, 0, (index) => (index === current ? "focus" : index === current + 1 && current >= 0 ? "done" : undefined)),
        ...[...counts].flatMap(([word, next], line): Shape[] => [
          { id: "key-" + word, kind: "box", x: 40, y: 64 + line * 38, width: 70, height: 30, text: word, state: word === changed ? "focus" : undefined },
          ...[...next].map(([follower, count], index): Shape => ({ id: "count-" + word + "-" + follower, kind: "box", x: 140 + index * 102, y: 64 + line * 38, width: 96, height: 30, text: follower + ": " + count, state: word === changed && follower === text[current + 1] ? "done" : undefined })),
        ]),
      ]);
    };
    show("Read the text, and look at all pairs of neighbors.");
    for (let index = 0; index + 1 < text.length; index += 1) {
      const [word, follower] = [text[index] as string, text[index + 1] as string];
      const next = counts.get(word) ?? new Map<string, number>();
      counts.set(word, next.set(follower, (next.get(follower) ?? 0) + 1));
      show("“" + follower + "” follows “" + word + "”." + ((next.get(follower) as number) > 1 ? " This is the second time." : ""), index);
    }
    return scene.frames;
  },
};

const choose: Animation = {
  title: "The counts are pieces of a ruler",
  numbers: { label: "Number from 0 to 5", initial: [3], count: [1, 1] },
  frames([first = 0]) {
    const scene = new Recorder();
    const number = ((first % 6) + 6) % 6;
    const pieces = [["fox", 2], ["river", 1], ["forest", 3]] as const;
    const unit = 60;
    let left = number;
    const show = (caption: string, current = -1, state: State = "focus"): void => {
      let x = 0;
      const shapes = pieces.map(([word, count], index): Shape => {
        const shape: Shape = { id: word, kind: "box", x: x + (count * unit) / 2, y: 0, width: count * unit - 4, height: 40, text: word, note: String(count), state: index === current ? state : index < current ? "muted" : undefined };
        x += count * unit;
        return shape;
      });
      scene.step(caption, [...shapes, label("arrow", "↓", (number + 0.5) * unit, -44), label("number", String(number), (number + 0.5) * unit, -66), label("left", "still to go: " + left, 3 * unit, 76)]);
    };
    show("The number " + number + " was rolled. Which word is at this place?");
    for (const [index, [word, count]] of pieces.entries()) {
      if (left < count) {
        show(left + " is less than " + count + ". The word is “" + word + "”.", index, "done");
        break;
      }
      show(left + " is not less than " + count + ". Subtract " + count + ", and go on.", index);
      left -= count;
    }
    return scene.frames;
  },
};

const chances: Animation = {
  title: "The same scores at different temperatures",
  numbers: { label: "Scores from 0 to 5", initial: [3, 2, 1, 0], count: [2, 6] },
  frames(numbers) {
    const scene = new Recorder();
    const scores = numbers.map((number) => Math.min(Math.max(number, 0), 5));
    for (const temperature of [1, 0.5, 0.2, 1, 2, 5, 20]) {
      const powers = scores.map((score) => Math.exp(score / temperature));
      const total = powers.reduce((sum, one) => sum + one, 0);
      const result = powers.map((power) => power / total);
      scene.step(
        "Temperature " + temperature + ": " + (temperature < 1 ? "the highest score gets nearly everything. The model is careful." : temperature > 4 ? "all words are nearly equally likely. The model is wild." : temperature === 1 ? "a higher score means a higher chance." : "the differences become smaller."),
        [
          ...result.map((chance, index): Shape => ({ id: "bar" + index, kind: "box", x: index * 90, y: -chance * 100, width: 60, height: Math.max(chance * 200, 3), text: "", state: chance === Math.max(...result) ? "done" : "compare" })),
          ...result.map((chance, index) => label("chance" + index, Math.round(100 * chance) + " %", index * 90, 20)),
          ...scores.map((score, index) => label("score" + index, "score " + score, index * 90, 44)),
          label("top", "", 0, -210),
        ],
      );
    }
    return scene.frames;
  },
};

const attention: Animation = {
  title: "What does “it” mean?",
  frames() {
    const scene = new Recorder();
    const text = ["the", "owl", "sleeps", "because", "it", "is", "tired"];
    const scores = [0, 3, 1, 0];
    const powers = scores.map(Math.exp);
    const total = powers.reduce((sum, one) => sum + one, 0);
    const percent = powers.map((power) => Math.round((100 * power) / total));
    const show = (caption: string, step: number): void => {
      const boxes = words(text, 120, (index) => (index === 4 ? "focus" : step >= 2 && index === 1 ? "done" : index > 4 ? "muted" : undefined));
      const shapes = boxes.flatMap((box, index): Shape[] => {
        if (index > 3 || step === 0) {
          return [box];
        }
        return [box, label("score" + index, step === 1 ? String(scores[index]) : percent[index] + " %", box.x, 160)];
      });
      if (step > 0) {
        shapes.push(rowLabel("scores", step === 1 ? "score" : "chance", 0, 160));
      }
      const it = boxes[4] as Shape;
      const links = step < 2 ? [] : boxes.slice(0, 4).map((box, index): Link => ({ id: "look" + index, from: "question", to: box.id, arrow: true, state: index === 1 ? "done" : "muted" }));
      scene.step(caption, [...shapes, { id: "question", kind: "box", x: it.x, y: 20, width: 190, height: 32, text: "looking for an animal", state: "focus" }], links);
    };
    show("The word “it” has a question.", 0);
    show("Each word before it has a key. The better the key fits the question, the higher the score.", 1);
    show("The scores become chances. The owl gets " + percent[1] + " % of the attention.", 2);
    show("So the meaning of “it” is now mostly the meaning of “owl”.", 2);
    return scene.frames;
  },
};

const tokens: Animation = {
  title: "The most frequent pair becomes one part",
  frames() {
    const scene = new Recorder();
    let parts = [..."low_lower_lowest"];
    const show = (caption: string, pair?: readonly [string, string], merged?: string): void => {
      const marked = new Set<number>();
      parts.forEach((part, index) => {
        if (pair !== undefined && part === pair[0] && parts[index + 1] === pair[1] && !marked.has(index)) {
          marked.add(index).add(index + 1);
        }
      });
      scene.step(caption, [...words(parts, 0, (index) => (marked.has(index) ? "focus" : parts[index] === merged ? "done" : undefined), "part"), rowLabel("count", parts.length + " parts", -10, 0)]);
    };
    show("At first, each letter is a part of its own.");
    for (let round = 0; round < 4; round += 1) {
      const counts = new Map<string, number>();
      parts.slice(1).forEach((part, index) => {
        const key = parts[index] + " " + part;
        counts.set(key, (counts.get(key) ?? 0) + 1);
      });
      const [best, count] = [...counts].reduce((one, other) => (other[1] > one[1] ? other : one));
      const [first, second] = best.split(" ") as [string, string];
      show("The pair “" + first + "” and “" + second + "” appears " + count + " times.", [first, second]);
      const next: string[] = [];
      for (let index = 0; index < parts.length; index += 1) {
        if (parts[index] === first && parts[index + 1] === second) {
          next.push(first + second);
          index += 1;
        } else {
          next.push(parts[index] as string);
        }
      }
      parts = next;
      show("Merge it. Now there are " + parts.length + " parts.", undefined, first + second);
    }
    return scene.frames;
  },
};

export const languageModelAnimations: Record<string, Animation> = {
  "model-followers": followers,
  "model-choose": choose,
  "model-chances": chances,
  "model-attention": attention,
  "model-tokens": tokens,
};
