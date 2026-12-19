/** Animations for the topic "Operating system". */
import { graph, itemsOf, label, row, rowLabel, type Item } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const UNIT = 34;

/** A block of a program on the axis of time. */
function block(id: string, program: number, start: number, length: number, y: number, state?: State): Shape {
  return { id, kind: "box", x: (start + length / 2) * UNIT, y, width: length * UNIT - 3, height: 34, text: String(program), state };
}

/** Numbers that are durations: from 1 to 6. */
const durationsOf = (numbers: readonly number[]): number[] => numbers.map((number) => (Math.abs(number - 1) % 6) + 1);

function oneAfterTheOther(title: string, sort: boolean): Animation {
  return {
    title,
    numbers: { label: "Durations from 1 to 6", initial: [5, 1, 2], count: [1, 4] },
    frames(numbers) {
      const scene = new Recorder();
      const durations = durationsOf(numbers);
      const order = durations.map((_, index) => index);
      if (sort) {
        order.sort((a, b) => (durations[a] as number) - (durations[b] as number));
      }
      const done: Shape[] = [];
      const finished: number[] = [];
      let time = 0;
      const show = (caption: string, rest: readonly number[]): void => {
        let x = 0;
        const waiting = rest.map((program): Shape => {
          const length = durations[program] as number;
          const shape = block("program" + program, program, x, length, 0);
          x += length + 0.3;
          return shape;
        });
        const average = finished.reduce((sum, one) => sum + one, 0) / Math.max(finished.length, 1);
        scene.step(caption, [
          rowLabel("queue-name", "queue", -10, 0),
          rowLabel("time-name", "processor", -10, 90),
          ...waiting,
          ...done.map((shape) => ({ ...shape })),
          ...(finished.length === 0 ? [] : [label("average", "ready after " + average.toFixed(1) + " on average", 120, 150)]),
        ]);
      };
      show(sort ? "The programs in the queue, sorted by their durations." : "The programs in the queue. The width is the duration.", order);
      order.forEach((program, index) => {
        const length = durations[program] as number;
        done.push({ ...block("program" + program, program, time, length, 90, "focus"), note: "until " + (time + length) });
        time += length;
        finished.push(time);
        show("Program " + program + " runs, and has finished at " + time + ".", order.slice(index + 1));
        done[done.length - 1] = { ...(done[done.length - 1] as Shape), state: "done" };
      });
      return scene.frames;
    },
  };
}

const roundRobin: Animation = {
  title: "Back to the end of the queue",
  numbers: { label: "Durations from 1 to 6", initial: [5, 1, 2], count: [1, 4] },
  frames(numbers) {
    const scene = new Recorder();
    const slice = 2;
    const left = durationsOf(numbers);
    const queue = left.map((_, index) => index);
    const done: Shape[] = [];
    let time = 0;
    const show = (caption: string, running = -1): void =>
      scene.step(caption, [
        rowLabel("queue-name", "queue", -10, 0),
        ...queue.map((program, index): Shape => ({ id: "program" + program, kind: "circle", x: 20 + index * 50, y: 0, text: String(program), note: "needs " + left[program] })),
        ...(running < 0 ? [] : [{ id: "program" + running, kind: "circle" as const, x: (time - 0.5) * UNIT, y: 70, text: String(running), state: "focus" as const }]),
        rowLabel("time-name", "time", -10, 130),
        ...done,
      ]);
    show("Each program may run for at most " + slice + " units of time.");
    while (queue.length > 0) {
      const program = queue.shift() as number;
      const length = Math.min(slice, left[program] as number);
      done.push(block("slice" + done.length, program, time, length, 130, "done"));
      time += length;
      left[program] = (left[program] as number) - length;
      show("Program " + program + " runs for " + length + ". It still needs " + left[program] + ".", program);
      if ((left[program] as number) > 0) {
        queue.push(program);
        show("It is not ready, so it goes back to the end of the queue.");
      }
    }
    show("All programs have finished. The time was shared fairly.");
    return scene.frames;
  },
};

/** The memory as a bar with used and free parts. `parts` are the start, the length, and what is there. */
function memoryBar(parts: ReadonlyArray<readonly [id: string, start: number, length: number, text: string, state?: State]>): Shape[] {
  const scale = 7;
  return parts.map(([id, start, length, text, state]) => ({
    id,
    kind: text === "" ? "slot" : "box",
    x: (start + length / 2) * scale,
    y: 0,
    width: length * scale - 2,
    height: 44,
    text,
    note: String(start),
    state,
  }));
}

const allocate: Animation = {
  title: "The first hole that is large enough",
  frames() {
    const scene = new Recorder();
    const used = [
      ["a", 0, 10, "in use", "muted"],
      ["b", 15, 15, "in use", "muted"],
      ["c", 50, 20, "in use", "muted"],
    ] as const;
    const wanted = (state?: State): Shape => ({ id: "new", kind: "box", x: 100, y: 100, width: 12 * 7 - 2, height: 44, text: "12", state });
    const holes = (first?: State, second?: State): Shape[] => memoryBar([["hole0", 10, 5, "", first], ["hole1", 30, 20, "", second], ["hole2", 70, 8, ""], ...used]);
    scene.step("A program needs 12 addresses. The empty parts are the holes.", [...holes(), wanted()]);
    scene.step("The first hole has only 5 addresses. That is not enough.", [...holes("wrong"), wanted("focus")]);
    scene.step("The second one has 20. It fits.", [...holes(undefined, "compare"), wanted("focus")]);
    scene.step("The program gets the beginning of the hole, at address 30. A smaller hole is left, from 42 to 49.", [
      ...memoryBar([["hole0", 10, 5, ""], ["hole1", 42, 8, ""], ["hole2", 70, 8, ""], ...used, ["new", 30, 12, "12", "done"]]),
    ]);
    return scene.frames;
  },
};

const mergeHoles: Animation = {
  title: "Neighbors become one",
  frames() {
    const scene = new Recorder();
    const rest = [
      ["a", 0, 10, "in use", "muted"],
      ["b", 30, 10, "in use", "muted"],
      ["c", 52, 18, "in use", "muted"],
    ] as const;
    const wanted = (state?: State): Shape => ({ id: "new", kind: "box", x: 260, y: 100, width: 18 * 7 - 2, height: 44, text: "18", state });
    scene.step("Four holes. A program that needs 18 addresses does not fit into any of them.", [...memoryBar([["h0", 10, 5, ""], ["h1", 15, 15, ""], ["h2", 40, 10, ""], ["h3", 50, 2, ""], ...rest]), wanted("wrong")]);
    scene.step("The first hole ends at 15, and the second one begins there. Merge them.", [...memoryBar([["h0", 10, 5, "", "compare"], ["h1", 15, 15, "", "compare"], ["h2", 40, 10, ""], ["h3", 50, 2, ""], ...rest]), wanted()]);
    scene.step("The third one begins at 40. There is a program between them, so it stays separate.", [...memoryBar([["h0", 10, 20, "", "done"], ["h2", 40, 10, "", "compare"], ["h3", 50, 2, ""], ...rest]), wanted()]);
    scene.step("The last one begins where the third one ends. Merge them, too.", [...memoryBar([["h0", 10, 20, ""], ["h2", 40, 12, "", "done"], ...rest]), wanted()]);
    scene.step("Now there is room for the program.", [...memoryBar([["h0", 28, 2, ""], ["h2", 40, 12, ""], ...rest, ["new", 10, 18, "18", "done"]])]);
    return scene.frames;
  },
};

const translate: Animation = {
  title: "From the page to the frame",
  numbers: { label: "Address from 0 to 399", initial: [207], count: [1, 1] },
  frames([first = 0]) {
    const address = ((first % 400) + 400) % 400;
    const scene = new Recorder();
    const frames = [4, 1, 9];
    const [page, place] = [Math.floor(address / 100), address % 100];
    const frame = frames[page];
    const table = (current = -1): Shape[] =>
      frames.flatMap((target, index): Shape[] => [
        { id: "page" + index, kind: "box", x: 150, y: index * 46, width: 70, text: "page " + index, state: index === current ? "compare" : undefined },
        { id: "frame" + index, kind: "box", x: 270, y: index * 46, width: 80, text: "frame " + target, state: index === current ? "done" : undefined },
      ]);
    const links = frames.map((_, index) => ({ id: "link" + index, from: "page" + index, to: "frame" + index, arrow: true }));
    const start: Shape = { id: "address", kind: "box", x: 0, y: 46, width: 60, text: String(address), note: "address", state: "focus" };
    scene.step("A program uses the address " + address + ".", [start, ...table()], links);
    const parts = [label("parts", "page " + page + ", place " + place, 0, 110)];
    scene.step("Each page has 100 addresses. So this is place " + place + " of page " + page + ".", [start, ...parts, ...table(page)], links);
    if (frame === undefined) {
      scene.step("Page " + page + " is not in the table: a page fault. The operating system has to help.", [{ ...start, state: "wrong" }, ...parts, ...table()], links);
    } else {
      const real: Shape = { id: "real", kind: "box", x: 400, y: 46, width: 70, text: String(frame * 100 + place), note: "real address", state: "done" };
      scene.step("The page is in frame " + frame + ". The real address is " + frame + " · 100 + " + place + " = " + (frame * 100 + place) + ".", [start, ...parts, ...table(page), real], links);
    }
    return scene.frames;
  },
};

const pageFaults: Animation = {
  title: "Which page was not used for the longest time?",
  numbers: { label: "Pages", initial: [1, 2, 1, 3, 4, 1, 2], count: [1, 10] },
  frames(pages) {
    const scene = new Recorder();
    const room = 3;
    const queue = itemsOf(pages, "request");
    const frames: Item[] = [];
    let faults = 0;
    const show = (caption: string, current: number, states: Record<number, State | undefined> = {}, leaving?: Item): void =>
      scene.step(caption, [
        rowLabel("pages-name", "pages", -24, 0),
        ...row(queue, { notes: null, slots: false, states: { [current]: "focus" } }),
        rowLabel("memory-name", "memory", -24, 80),
        ...row(Array.from({ length: room }, (_, index) => frames[index] ?? null), { y: 80, states, notes: (index) => (index === 0 ? "oldest" : index === room - 1 ? "newest" : "") }),
        ...(leaving === undefined ? [] : [{ id: leaving.id, kind: "box" as const, x: 0, y: 160, width: 36, height: 36, text: leaving.text, state: "wrong" as const }]),
        label("faults", "page faults: " + faults, 260, 80),
      ]);
    show("There is room for " + room + " pages. The one that was used last is on the right.", -1);
    pages.forEach((page, index) => {
      const known = frames.findIndex((frame) => frame.text === String(page));
      if (known >= 0) {
        frames.push(...frames.splice(known, 1));
        show("Page " + page + " is in the memory. Now it is the newest one.", index, { [frames.length - 1]: "done" });
        return;
      }
      faults += 1;
      const leaving = frames.length === room ? frames.shift() : undefined;
      frames.push({ id: "page" + index, text: String(page) });
      show("Page " + page + " has to be loaded." + (leaving === undefined ? "" : " Page " + leaving.text + " was not used for the longest time, so it has to go."), index, { [frames.length - 1]: "focus" }, leaving);
    });
    return scene.frames;
  },
};

const deadlock: Animation = {
  title: "Who waits for whom?",
  frames() {
    const scene = new Recorder();
    const places = [[0, 60], [90, 0], [90, 120], [270, 0], [270, 120], [-100, 60]] as const;
    const next: Record<number, number> = { 0: 1, 1: 2, 2: 0, 3: 4, 5: 0 };
    const edges = Object.entries(next).map(([from, to]) => ({ from: Number(from), to }));
    for (const start of [3, 5]) {
      const visited: number[] = [];
      let program = start;
      const show = (caption: string, state: State): void => {
        const states = { ...Object.fromEntries(visited.map((one) => [one, "compare" as const])), [program]: state };
        const { shapes, links } = graph(places, edges, { directed: true, states });
        scene.step(caption, shapes, links);
      };
      show("Is program " + start + " stuck? An arrow means “waits for”.", "focus");
      for (;;) {
        visited.push(program);
        const other = next[program];
        if (other === undefined) {
          show("Program " + program + " does not wait, so it will finish. Nobody in this chain is stuck.", "done");
          break;
        }
        program = other;
        if (visited.includes(program)) {
          show("It waits for program " + program + ", where we have been before. This is a circle: program " + start + " is stuck forever.", "wrong");
          break;
        }
        show("It waits for program " + program + ".", "focus");
      }
    }
    return scene.frames;
  },
};

export const operatingSystemAnimations: Record<string, Animation> = {
  "os-first-come": oneAfterTheOther("One after the other", false),
  "os-shortest-first": oneAfterTheOther("The shortest one first", true),
  "os-round-robin": roundRobin,
  "os-allocate": allocate,
  "os-merge-holes": mergeHoles,
  "os-translate": translate,
  "os-page-faults": pageFaults,
  "os-deadlock": deadlock,
};
