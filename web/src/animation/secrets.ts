/** Animations for the topic "Secrets". */
import { itemsOf, label, row, rowLabel } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const shift: Animation = {
  title: "Each letter moves by the same number of places",
  numbers: { label: "Shift from 1 to 25", initial: [3], count: [1, 1] },
  frames([first = 0]) {
    const key = ((((first - 1) % 25) + 25) % 25) + 1;
    const scene = new Recorder();
    const text = [..."dawn"];
    const result: string[] = [];
    const code = (letter: string): number => letter.charCodeAt(0) - 97;
    const letterOf = (number: number): string => String.fromCharCode(97 + (number % 26));
    const width = 30;
    const show = (caption: string, current = -1, target = -1): void =>
      scene.step(caption, [
        ...Array.from({ length: 26 }, (_, index): Shape => ({
          id: "letter" + index,
          kind: "box",
          x: index * width,
          y: 0,
          width: width - 4,
          height: 30,
          text: letterOf(index),
          state: index === current ? "focus" : index === target ? "done" : undefined,
        })),
        rowLabel("plain-name", "message", 260, 80),
        ...row(itemsOf(text, "plain"), { x: 290, y: 80, notes: null, slots: false, states: { [result.length - (target >= 0 ? 1 : 0)]: current >= 0 ? "focus" : undefined } }),
        rowLabel("secret-name", "secret", 260, 136),
        ...row(Array.from({ length: text.length }, (_, index) => (result[index] === undefined ? null : { id: "secret" + index, text: result[index] as string })), { x: 290, y: 136, notes: null }),
      ]);
    show("The key is " + key + ". Move every letter " + key + " places to the right.");
    for (const letter of text) {
      const from = code(letter);
      show("The letter " + letter + ".", from);
      const to = (from + key) % 26;
      result.push(letterOf(to));
      show(from + key >= 26 ? "After z it goes on with a: " + letter + " becomes " + letterOf(to) + "." : letter + " becomes " + letterOf(to) + ".", from, to);
    }
    show("The secret message is “" + result.join("") + "”.");
    return scene.frames;
  },
};

const guess: Animation = {
  title: "Which letter is the most frequent one?",
  frames() {
    const scene = new Recorder();
    const secret = "wkh wuhh qhduhvw wkh eulgjh";
    const counts = new Map<string, number>();
    const show = (caption: string, position: number, states: Record<string, State> = {}): void => {
      const letters = [...counts.keys()].sort();
      scene.step(caption, [
        ...[...secret].flatMap((letter, index): Shape[] => (letter === " " ? [] : [{ id: "text" + index, kind: "box", x: index * 24, y: 0, width: 22, height: 30, text: letter, state: index < position ? "muted" : undefined }])),
        ...letters.map((letter, index): Shape => ({ id: "count-" + letter, kind: "box", x: 20 + index * 48, y: 200 - (counts.get(letter) as number) * 8, width: 34, height: (counts.get(letter) as number) * 16, text: String(counts.get(letter)), state: states[letter] })),
        ...letters.map((letter, index) => label("name-" + letter, letter, 20 + index * 48, 218)),
      ]);
    };
    show("Count how often each letter appears.", 0);
    let position = 0;
    for (const word of secret.split(" ")) {
      for (const letter of word) {
        counts.set(letter, (counts.get(letter) ?? 0) + 1);
      }
      position += word.length + 1;
      show("The letters of “" + word + "” are counted.", position);
    }
    show("The h is the most frequent one.", secret.length, { h: "focus" });
    show("In English, this is usually the e. From e to h there are 3 places, so the key is 3.", secret.length, { h: "done" });
    return scene.frames;
  },
};

const xor: Animation = {
  title: "The same key encrypts and decrypts",
  numbers: { label: "Message (0 or 1)", initial: [1, 1, 0, 0, 1, 0], count: [1, 8] },
  frames(numbers) {
    const scene = new Recorder();
    const message = numbers.map((number) => Math.abs(number) % 2);
    const key = [1, 0, 1, 0, 0, 1, 1, 0].slice(0, message.length);
    const rows: Array<{ name: string; bits: Array<number | null> }> = [
      { name: "message", bits: message },
      { name: "key", bits: key },
      { name: "encrypted", bits: message.map(() => null) },
      { name: "key again", bits: key },
      { name: "decrypted", bits: message.map(() => null) },
    ];
    const show = (caption: string, visible: number, column = -1): void =>
      scene.step(
        caption,
        rows.slice(0, visible).flatMap(({ name, bits }, index) => [
          rowLabel("name" + index, name, -24, index * 48),
          ...row(
            bits.map((bit, position) => (bit === null ? null : { id: "bit" + index + "-" + position, text: String(bit) })),
            { y: index * 48, name: "slot" + index + "-", notes: null, states: { [column]: index % 2 === 1 ? "compare" : index === visible - 1 ? "done" : "focus" } },
          ),
        ]),
      );
    show("The key is random, and as long as the message.", 3);
    for (const [from, to] of [[0, 2], [2, 4]] as const) {
      if (from === 2) {
        show("The receiver has the same key, and does the same once more.", 5);
      }
      message.forEach((_, column) => {
        const [bit, other] = [rows[from]?.bits[column] as number, key[column] as number];
        const result = bit === other ? 0 : 1;
        (rows[to] as { bits: Array<number | null> }).bits[column] = result;
        show(other === 1 ? "The key is 1: turn the " + bit + " around." : "The key is 0: the " + bit + " stays.", to + 1, column);
      });
    }
    show("The message is back.", 5);
    return scene.frames;
  },
};

const power: Animation = {
  title: "Square the base, halve the exponent",
  numbers: { label: "Exponent from 1 to 1000", initial: [13], count: [1, 1] },
  frames([first = 0]) {
    const scene = new Recorder();
    const modulus = 7;
    let exponent = Math.min(Math.max(first, 1), 1000);
    const start = exponent;
    let base = 3;
    let result = 1;
    const show = (caption: string, states: { base?: State; exponent?: State; result?: State } = {}): void =>
      scene.step(caption, [
        { id: "base", kind: "box", x: 0, y: 0, width: 70, text: String(base), note: "base", state: states.base },
        { id: "exponent", kind: "box", x: 110, y: 0, width: 70, text: String(exponent), note: "exponent", state: states.exponent },
        { id: "result", kind: "box", x: 220, y: 0, width: 70, text: String(result), note: "result", state: states.result },
        { id: "bits", kind: "text", x: 110, y: 76, text: "exponent in binary: " + exponent.toString(2) },
      ]);
    show("What is the remainder of 3^" + start + " divided by " + modulus + "?");
    while (exponent > 0) {
      if (exponent % 2 === 1) {
        const product = result * base;
        const before = result;
        result = product % modulus;
        show("The exponent is odd: " + before + " · " + base + " = " + product + ", and the remainder is " + result + ".", { exponent: "compare", result: "done" });
      } else {
        show("The exponent is even. The result stays.", { exponent: "compare" });
      }
      const square = base * base;
      base = square % modulus;
      exponent = Math.floor(exponent / 2);
      show("Square the base: " + square + ", remainder " + base + ". Halve the exponent: " + exponent + ".", { base: "focus", exponent: "focus" });
    }
    show("The exponent is 0. The result is " + result + ".", { result: "done" });
    return scene.frames;
  },
};

const exchange: Animation = {
  title: "Everybody can hear what is sent",
  frames() {
    const scene = new Recorder();
    const [left, right, middle] = [0, 460, 230];
    const texts = new Map<string, Shape>();
    const put = (id: string, text: string, x: number, y: number, state?: State): void => {
      texts.set(id, { id, kind: "box", x, y, width: 150, height: 32, text, state });
    };
    const show = (caption: string): void => {
      scene.step(caption, [label("alice", "Alice", left, -40), label("bob", "Bob", right, -40), label("everybody", "everybody hears", middle, -40), ...texts.values()]);
      for (const [id, shape] of texts) {
        texts.set(id, { ...shape, state: undefined });
      }
    };
    put("public", "P = 23, G = 5", middle, 0, "focus");
    show("The numbers P and G are public.");
    put("a", "a = 6", left, 44, "focus");
    put("b", "b = 15", right, 44, "focus");
    show("Each one chooses a secret number, and tells it nobody.");
    put("A", "A = 5^6 mod 23 = 8", left, 88, "done");
    show("Alice calculates her public number.");
    put("A", "A = 8", middle, 88, "focus");
    show("She sends it to Bob. Everybody hears the 8, but nobody can calculate the 6 from it.");
    put("B", "B = 5^15 mod 23 = 19", right, 132, "done");
    show("Bob calculates his public number.");
    put("B", "B = 19", middle, 132, "focus");
    show("He sends it to Alice.");
    put("keyA", "19^6 mod 23 = 2", left, 190, "done");
    show("Alice takes Bob's number and her secret.");
    put("keyB", "8^15 mod 23 = 2", right, 190, "done");
    show("Bob takes Alice's number and his secret. He gets the same key!");
    return scene.frames;
  },
};

const chain: Animation = {
  title: "One changed letter breaks the chain",
  frames() {
    const scene = new Recorder();
    const code = (before: number, text: string): number => [...text].reduce((sum, letter) => (sum * 31 + letter.charCodeAt(0)) % 9973, before + 7);
    const texts = ["Ana pays Ben 5", "Ben pays Cem 2", "Cem pays Ana 1"];
    const stored: number[] = [];
    texts.forEach((text, index) => stored.push(code(stored[index - 1] ?? 0, text)));
    const show = (caption: string, states: { text?: Record<number, State>; code?: Record<number, State> } = {}): void => {
      scene.step(
        caption,
        texts.flatMap((text, index): Shape[] => [
          { id: "text" + index, kind: "box", x: index * 190, y: 0, width: 150, text, note: "block " + index, noteAbove: true, state: states.text?.[index] },
          { id: "code" + index, kind: "box", x: index * 190, y: 60, width: 90, text: String(stored[index]), state: states.code?.[index] },
        ]),
        [1, 2].map((index) => ({ id: "link" + index, from: "code" + (index - 1), to: "text" + index, arrow: true })),
      );
    };
    show("Each fingerprint depends on the text above it and on the fingerprint before.");
    texts[0] = "Ana pays Ben 500";
    show("Somebody changes block 0.", { text: { 0: "wrong" } });
    show("Calculate its fingerprint: " + code(0, texts[0]) + ". But " + stored[0] + " is stored. The change is found.", { text: { 0: "wrong" }, code: { 0: "wrong" } });
    stored[0] = code(0, texts[0]);
    show("So they repair the fingerprint, too.", { text: { 0: "wrong" }, code: { 0: "done" } });
    show("But now block 1 is wrong: with the new fingerprint before it, it should be " + code(stored[0], texts[1] as string) + ".", { code: { 0: "compare", 1: "wrong" } });
    show("They would have to repair all blocks up to the end.", { code: { 1: "wrong", 2: "wrong" } });
    return scene.frames;
  },
};

export const secretAnimations: Record<string, Animation> = {
  "secrets-shift": shift,
  "secrets-guess": guess,
  "secrets-xor": xor,
  "secrets-power": power,
  "secrets-exchange": exchange,
  "secrets-chain": chain,
};
