/** Animations for the topic "Threads". */
import { label, row, rowLabel } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const STEP = 64;

/** Two threads with their steps, and what is between them. */
function lanes(steps: readonly (readonly string[])[], done: readonly number[], current?: { thread: number; state: State }): Shape[] {
  return steps.flatMap((list, thread) => [
    rowLabel("thread" + thread, "thread " + thread, -10, thread * 190),
    ...list.map((text, index): Shape => ({
      id: "step" + thread + "-" + index,
      kind: "box",
      x: 30 + index * STEP,
      y: thread * 190,
      width: STEP - 6,
      height: 32,
      text,
      state: current?.thread === thread && index === done[thread] ? current.state : index < (done[thread] as number) ? "muted" : undefined,
    })),
  ]);
}

/** Both threads add 1 to the counter, in the given order. */
function counterScene(title: string, orders: ReadonlyArray<readonly number[]>, locked: boolean): Animation {
  const steps = locked ? ["lock", "read", "add", "write", "unlock"] : ["read", "add", "write"];
  return {
    title,
    frames() {
      const scene = new Recorder();
      for (const order of orders) {
        const done: [number, number] = [0, 0];
        const register: Array<number | null> = [null, null];
        let counter = 0;
        let holder: number | null = null;
        const show = (caption: string, current?: { thread: number; state: State }, states: { counter?: State; register?: State } = {}): void => {
          const shapes: Shape[] = [
            ...lanes([steps, steps], done, current),
            { id: "counter", kind: "box", x: 60, y: 95, width: 54, text: String(counter), note: "counter", state: states.counter },
            ...([0, 1] as const).map((thread): Shape => ({
              id: "register" + thread,
              kind: "box",
              x: 30 + steps.length * STEP + 20,
              y: thread * 190,
              width: 54,
              text: register[thread] === null ? "" : String(register[thread]),
              note: "register",
              state: current?.thread === thread ? states.register : undefined,
            })),
          ];
          if (locked) {
            shapes.push({ id: "lock", kind: "circle", width: 46, height: 46, x: 190, y: 95, text: holder === null ? "free" : String(holder), note: "lock", state: holder === null ? undefined : "compare" });
          }
          scene.step(caption, shapes);
        };
        show(orders.length > 1 ? "The order " + order.join(" ") + ". The right result is 2." : "Both threads want to add 1. The right result is 2.");
        for (const thread of order) {
          const step = steps[done[thread] as number];
          if (step === undefined) {
            continue;
          }
          const name = "Thread " + thread;
          if (step === "lock") {
            if (holder !== null) {
              show(name + " wants the lock, but thread " + holder + " has it. It has to wait.", { thread, state: "wrong" });
              continue;
            }
            holder = thread;
            show(name + " takes the lock.", { thread, state: "focus" });
          } else if (step === "unlock") {
            holder = null;
            show(name + " gives the lock back.", { thread, state: "focus" });
          } else if (step === "read") {
            register[thread] = counter;
            show(name + " reads the counter: " + counter + ".", { thread, state: "focus" }, { counter: "compare", register: "done" });
          } else if (step === "add") {
            register[thread] = (register[thread] ?? 0) + 1;
            show(name + " adds 1 in its register.", { thread, state: "focus" }, { register: "done" });
          } else {
            counter = register[thread] ?? 0;
            show(name + " writes " + counter + ".", { thread, state: "focus" }, { counter: "done", register: "compare" });
          }
          done[thread] = (done[thread] as number) + 1;
        }
        show(counter === 2 ? "The counter is 2. That is right." : "The counter is " + counter + ", although both have added 1. One update is lost.", undefined, { counter: counter === 2 ? "done" : "wrong" });
      }
      return scene.frames;
    },
  };
}

const lostUpdate = counterScene("Two orders, two results", [[0, 0, 0, 1, 1, 1], [0, 1, 0, 1, 0, 1]], false);
const lock = counterScene("Who wants to enter needs the key", [[0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 1, 1, 1]], true);

const allOrders: Animation = {
  title: "Either thread 0 or thread 1 goes first",
  frames() {
    const scene = new Recorder();
    const shapes: Shape[] = [];
    const links: Link[] = [];
    const results: string[] = [];
    let leaf = 0;
    const visit = (path: string, a: number, b: number): number => {
      const index = shapes.length;
      const id = "node" + path;
      shapes.push({ id, kind: "circle", x: leaf * 80, y: path.length * 72, text: path === "" ? "·" : path.slice(-1), state: "focus" });
      if (path !== "") {
        links.push({ id: "link" + path, from: "node" + path.slice(0, -1), to: id });
      }
      const show = (caption: string): void => scene.step(caption, shapes, links);
      const children: number[] = [];
      if (a + b === 0) {
        shapes[index] = { ...(shapes[index] as Shape), state: "done", note: path };
        results.push(path);
        show("No steps are left. This is the order " + path + ", number " + results.length + ".");
        leaf += 1;
        return (leaf - 1) * 80;
      }
      show(path === "" ? "Each thread has 2 steps. Who goes first?" : "Thread 0 has " + a + " left, and thread 1 has " + b + ".");
      shapes[index] = { ...(shapes[index] as Shape), state: undefined };
      if (a > 0) {
        children.push(visit(path + "0", a - 1, b));
      }
      if (b > 0) {
        children.push(visit(path + "1", a, b - 1));
      }
      const x = children.reduce((sum, one) => sum + one, 0) / children.length;
      shapes[index] = { ...(shapes[index] as Shape), x };
      return x;
    };
    visit("", 2, 2);
    scene.step("There are " + results.length + " orders.", shapes, links);
    return scene.frames;
  },
};

const deadlock: Animation = {
  title: "Both have one lock, and both want the other one",
  frames() {
    const scene = new Recorder();
    const programs = [
      ["lock 0", "lock 1", "unlock 1", "unlock 0"],
      ["lock 1", "lock 0", "unlock 0", "unlock 1"],
    ] as const;
    for (const order of [
      [0, 0, 1, 0, 0, 1, 1, 1, 1],
      [0, 1, 0, 1],
    ]) {
      const done: [number, number] = [0, 0];
      const holders: Array<number | null> = [null, null];
      const waits = new Map<number, number>();
      const show = (caption: string, current?: { thread: number; state: State }): void => {
        const links: Link[] = [
          ...holders.flatMap((holder, index): Link[] => (holder === null ? [] : [{ id: "has" + index, from: "lock" + index, to: "name" + holder, state: "done", arrow: true }])),
          ...[...waits].map(([thread, index]): Link => ({ id: "wants" + thread, from: "name" + thread, to: "lock" + index, state: "wrong", arrow: true })),
        ];
        scene.step(
          caption,
          [
            ...programs.flatMap((list, thread): Shape[] => [
              { id: "name" + thread, kind: "circle", x: 0, y: thread * 190, text: String(thread), note: "thread", noteAbove: thread === 0 },
              ...list.map((text, index): Shape => ({
                id: "step" + thread + "-" + index,
                kind: "box",
                x: 90 + index * 78,
                y: thread * 190,
                width: 72,
                height: 32,
                text,
                state: current?.thread === thread && index === done[thread] ? current.state : index < (done[thread] as number) ? "muted" : undefined,
              })),
            ]),
            ...holders.map((holder, index): Shape => ({ id: "lock" + index, kind: "box", x: -50 + index * 100, y: 95, width: 60, text: "lock " + index, state: holder === null ? undefined : "compare" })),
          ],
          links,
        );
      };
      show(waits.size === 0 && order.length > 4 ? "Each thread needs both locks. First, a lucky order." : "The same threads, but now they take turns.");
      for (const thread of order) {
        const step = programs[thread]?.[done[thread] as number];
        if (step === undefined) {
          continue;
        }
        const index = Number(step.slice(-1));
        if (step.startsWith("lock")) {
          if (holders[index] !== null) {
            waits.set(thread, index);
            show("Thread " + thread + " wants lock " + index + ", but thread " + holders[index] + " has it.", { thread, state: "wrong" });
            continue;
          }
          waits.delete(thread);
          holders[index] = thread;
          show("Thread " + thread + " gets lock " + index + ".", { thread, state: "focus" });
        } else {
          holders[index] = null;
          show("Thread " + thread + " gives lock " + index + " back.", { thread, state: "focus" });
        }
        done[thread] = (done[thread] as number) + 1;
      }
      show(waits.size === 2 ? "Each one waits for the other. The arrows form a circle: a deadlock." : "Both threads have finished.");
    }
    return scene.frames;
  },
};

const buffer: Animation = {
  title: "A queue with a limited size",
  frames() {
    const scene = new Recorder();
    const capacity = 3;
    const items: number[] = [];
    let next = 1;
    const waits: [number, number] = [0, 0];
    const used: number[] = [];
    const show = (caption: string, thread = -1, wrong = false): void => {
      const state = (one: number): State | undefined => (one === thread ? (wrong ? "wrong" : "focus") : undefined);
      scene.step(caption, [
        { id: "producer", kind: "box", x: -120, y: 0, width: 84, text: "producer", note: "waits: " + waits[0], state: state(0) },
        ...row(
          Array.from({ length: capacity }, (_, index) => (items[index] === undefined ? null : { id: "item" + items[index], text: String(items[index]) })),
          { notes: null },
        ),
        { id: "consumer", kind: "box", x: 210, y: 0, width: 84, text: "consumer", note: "waits: " + waits[1], state: state(1) },
        ...used.slice(-1).map((item): Shape => ({ id: "item" + item, kind: "box", x: 290, y: 0, width: 36, height: 36, text: String(item), state: "muted" })),
        label("buffer", "buffer", 44, -44),
      ]);
    };
    show("There is room for " + capacity + " elements between the two threads.");
    for (const thread of [1, 0, 0, 1, 0, 0, 0, 1, 1, 1, 1]) {
      if (thread === 0 && items.length < capacity) {
        items.push(next);
        show("The producer adds element " + next + ".", 0);
        next += 1;
      } else if (thread === 1 && items.length > 0) {
        used.push(items.shift() as number);
        show("The consumer takes element " + used[used.length - 1] + ".", 1);
      } else {
        waits[thread] = (waits[thread] as number) + 1;
        show(thread === 0 ? "The buffer is full. The producer has to wait." : "The buffer is empty. The consumer has to wait.", thread, true);
      }
    }
    return scene.frames;
  },
};

const workers: Animation = {
  title: "Who is free takes the next task",
  numbers: { label: "Durations from 1 to 8", initial: [3, 2, 4, 1, 2], count: [1, 6] },
  frames(numbers) {
    const scene = new Recorder();
    const unit = 20;
    const tasks = numbers.map((number) => (Math.abs(number - 1) % 8) + 1);
    const busy = [0, 0];
    const placed: Shape[] = [];
    const block = (index: number, start: number, y: number, state?: State): Shape => {
      const length = tasks[index] as number;
      return { id: "task" + index, kind: "box", x: (start + length / 2) * unit, y, width: length * unit - 3, height: 34, text: String(length), state };
    };
    const show = (caption: string, from: number): void => {
      let x = 0;
      const waiting = tasks.slice(from).map((length, index) => {
        const shape = block(from + index, x, 0);
        x += length + 0.3;
        return shape;
      });
      scene.step(caption, [
        rowLabel("tasks-name", "tasks", -10, 0),
        ...waiting,
        ...busy.flatMap((time, worker) => [rowLabel("worker" + worker, "worker " + worker, -10, 80 + worker * 56), label("until" + worker, "until " + time, time * unit + 34, 80 + worker * 56)]),
        ...placed,
      ]);
    };
    show("The tasks, and two workers without work.", 0);
    tasks.forEach((length, index) => {
      const worker = (busy[0] as number) <= (busy[1] as number) ? 0 : 1;
      placed.push(block(index, busy[worker] as number, 80 + worker * 56, "focus"));
      busy[worker] = (busy[worker] as number) + length;
      show("Worker " + worker + " is free first, and takes the next task.", index + 1);
      placed[index] = { ...(placed[index] as Shape), state: "done" };
    });
    const total = tasks.reduce((sum, one) => sum + one, 0);
    show("Everything is done after " + Math.max(...busy) + ". One worker would need " + total + ".", tasks.length);
    return scene.frames;
  },
};

export const threadAnimations: Record<string, Animation> = {
  "threads-lost-update": lostUpdate,
  "threads-all-orders": allOrders,
  "threads-lock": lock,
  "threads-deadlock": deadlock,
  "threads-buffer": buffer,
  "threads-workers": workers,
};
