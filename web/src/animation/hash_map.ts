/** Animations for the topic "Hash map". */
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

interface Entry {
  key: string;
  value: number;
}

function hash(key: string): number {
  return [...key].reduce((result, letter) => result * 31 + letter.charCodeAt(0), 0);
}

/** Buckets below each other. The entries of a bucket are side by side. */
class MapScene extends Recorder {
  buckets: Entry[][] = [[], [], [], []];

  get length(): number {
    return this.buckets.reduce((sum, bucket) => sum + bucket.length, 0);
  }

  indexOf(key: string): number {
    return hash(key) % this.buckets.length;
  }

  add(entry: Entry): void {
    this.buckets[this.indexOf(entry.key)]?.push(entry);
  }

  show(caption: string, options: { bucket?: number; states?: Record<string, State>; others?: Shape[] } = {}): void {
    const { bucket: focused, states = {}, others = [] } = options;
    this.step(caption, [
      ...this.buckets.flatMap((bucket, index): Shape[] => [
        { id: "bucket" + index, kind: "box", x: 0, y: index * 40, text: String(index), width: 34, height: 34, state: index === focused ? "focus" : undefined },
        ...bucket.map((entry, position): Shape => ({
          id: entry.key,
          kind: "box",
          x: 68 + position * 78,
          y: index * 40,
          text: entry.key + ": " + entry.value,
          width: 72,
          height: 32,
          state: states[entry.key],
        })),
      ]),
      ...others,
    ]);
  }

  describe(key: string): string {
    return "hash(" + key + ") = " + hash(key) + ", and " + hash(key) + " % " + this.buckets.length + " = " + this.indexOf(key) + ".";
  }

  /** Compares `key` with the entries of its bucket. Returns the entry or null. */
  search(key: string): Entry | null {
    const index = this.indexOf(key);
    for (const entry of this.buckets[index] as Entry[]) {
      const equal = entry.key === key;
      this.show("Compare the keys: " + key + " and " + entry.key + (equal ? " are equal." : " are different. Go on."), { bucket: index, states: { [entry.key]: equal ? "done" : "compare" } });
      if (equal) {
        return entry;
      }
    }
    return null;
  }

  grow(): void {
    const old = this.buckets;
    this.buckets = Array.from({ length: 2 * old.length }, () => []);
    const waiting = old.flat();
    const place = (entry: Entry, index: number): Shape => ({ id: entry.key, kind: "box", x: 360, y: index * 40, text: entry.key + ": " + entry.value, width: 72, height: 32, state: "muted" });
    this.show("Create twice as many buckets. All entries have to be distributed again.", { others: waiting.map(place) });
    waiting.forEach((entry, index) => {
      this.add(entry);
      this.show(this.describe(entry.key) + (old.findIndex((bucket) => bucket.includes(entry)) === this.indexOf(entry.key) ? " The same bucket as before." : " Another bucket than before."), {
        bucket: this.indexOf(entry.key),
        states: { [entry.key]: "done" },
        others: waiting.slice(index + 1).map((other, position) => place(other, index + 1 + position)),
      });
    });
  }
}

const insert: Animation = {
  title: "Adding animals to a hash map",
  frames() {
    const scene = new MapScene();
    scene.show("A map with 4 empty buckets. It will count animals.");
    const add = (key: string, value: number): void => {
      const waiting = { key, value };
      const shape: Shape = { id: key, kind: "box", x: 68, y: -60, text: key + ": " + value, width: 72, height: 32, state: "focus" };
      const known = (scene.buckets[scene.indexOf(key)] as Entry[]).some((entry) => entry.key === key);
      scene.show("insert(" + key + ", " + value + "): " + scene.describe(key), { bucket: scene.indexOf(key), others: known ? [] : [shape] });
      const entry = scene.search(key);
      if (entry !== null) {
        entry.value = value;
        scene.show("The key is there already. Only replace its value.", { states: { [key]: "done" } });
        return;
      }
      if (scene.length === scene.buckets.length) {
        scene.show("The key is new, but there are as many entries as buckets. The map has to grow first.");
        scene.grow();
      }
      scene.add(waiting);
      scene.show("The key is new. Add it to bucket " + scene.indexOf(key) + ".", { bucket: scene.indexOf(key), states: { [key]: "done" } });
    };
    add("cat", 3);
    add("ant", 8);
    add("cow", 1);
    add("cat", 4);
    add("dog", 2);
    add("owl", 5);
    return scene.frames;
  },
};

function filled(): MapScene {
  const scene = new MapScene();
  for (const [key, value] of [["cat", 4], ["ant", 8], ["cow", 1], ["dog", 2]] as const) {
    scene.add({ key, value });
  }
  return scene;
}

const get: Animation = {
  title: "Looking up keys",
  frames() {
    const scene = filled();
    scene.show("A map with four entries.");
    for (const key of ["cat", "cow", "fox"]) {
      scene.show("get(" + key + "): " + scene.describe(key) + " Only look into this bucket.", { bucket: scene.indexOf(key) });
      const entry = scene.search(key);
      scene.show(
        entry === null ? key + " is not in its bucket. So it is nowhere in the map." : "The value for " + key + " is " + entry.value + ".",
        entry === null ? { bucket: scene.indexOf(key) } : { states: { [key]: "done" } },
      );
    }
    return scene.frames;
  },
};

const grow: Animation = {
  title: "Twice as many buckets",
  frames() {
    const scene = filled();
    scene.show("There are as many entries as buckets. Time to grow.");
    scene.grow();
    scene.show("The buckets are short again.");
    return scene.frames;
  },
};

export const hashMapAnimations: Record<string, Animation> = {
  "hash-map-insert": insert,
  "hash-map-get": get,
  "hash-map-grow": grow,
};
