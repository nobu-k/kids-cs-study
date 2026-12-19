/** Animations for the topics "Database", "B-tree" and "Many computers". */
import { itemsOf, label, ringPlace, row, rowLabel } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const ORDERS = [[2, 30], [1, 12], [2, 7], [3, 99], [1, 5]] as const;

const cell = (id: string, x: number, y: number, width: number, text: string, state?: State): Shape => ({ id, kind: "box", x, y, width, height: 30, text, state });

/** The table with the orders. */
function orders(states: Record<number, State | undefined> = {}, x = 0): Shape[] {
  return [
    label("customer-name", "customer", x + 70, -34),
    label("price-name", "price", x + 150, -34),
    ...ORDERS.flatMap(([customer, price], index) => [
      label("position" + index, String(index), x, index * 36),
      cell("customer" + index, x + 70, index * 36, 74, String(customer), states[index]),
      cell("price" + index, x + 150, index * 36, 74, String(price), states[index]),
    ]),
  ];
}

const index: Animation = {
  title: "First build the index, then ask",
  frames() {
    const scene = new Recorder();
    const lists = new Map<number, number[]>();
    const show = (caption: string, states: Record<number, State | undefined> = {}, current = -1): void =>
      scene.step(caption, [
        ...orders(states),
        label("index-name", "index", 330, -34),
        ...[1, 2, 3].flatMap((customer, line): Shape[] => [
          { id: "key" + customer, kind: "circle", x: 270, y: line * 54 + 10, width: 36, height: 36, text: String(customer), state: customer === current ? "focus" : undefined },
          cell("list" + customer, 350, line * 54 + 10, 90, (lists.get(customer) ?? []).join(", "), customer === current ? "done" : undefined),
        ]),
      ]);
    show("The index will say where the orders of each customer are.");
    ORDERS.forEach(([customer], position) => {
      lists.set(customer, [...(lists.get(customer) ?? []), position]);
      show("Row " + position + " belongs to customer " + customer + ". Write down the position.", { [position]: "focus" }, customer);
    });
    show("Which orders has customer 2? Look into the index: the positions 0 and 2.", {}, 2);
    show("Only these two rows are read.", { 0: "done", 2: "done" }, 2);
    return scene.frames;
  },
};

const range: Animation = {
  title: "Where do the prices from 10 to 50 begin?",
  frames() {
    const scene = new Recorder();
    const prices = [1, 5, 7, 12, 30, 48, 60, 99];
    const items = itemsOf(prices);
    const show = (caption: string, states: Record<number, State | undefined>): void => scene.step(caption, row(items, { states }));
    const search = (wanted: number, name: string): number => {
      let [low, high] = [0, prices.length];
      while (low < high) {
        const middle = Math.floor((low + high) / 2);
        const price = prices[middle] as number;
        const smaller = price < wanted;
        const states = Object.fromEntries(prices.map((_, position) => [position, position === middle ? "focus" : position >= low && position < high ? undefined : "muted"])) as Record<number, State | undefined>;
        show("Look for " + name + ". " + price + " is " + (smaller ? "smaller than " : "at least ") + wanted + ", so go on " + (smaller ? "on the right." : "on the left."), states);
        if (smaller) {
          low = middle + 1;
        } else {
          high = middle;
        }
      }
      return low;
    };
    show("The prices are sorted.", {});
    const start = search(10, "the beginning");
    show("The first price that is at least 10 is at position " + start + ".", { [start]: "compare" });
    const end = search(51, "the end");
    show("The first price that is greater than 50 is at position " + end + ".", { [start]: "compare", [end]: "wrong" });
    show("Everything between them is the answer.", Object.fromEntries(prices.map((_, position) => [position, position >= start && position < end ? "done" : "muted"])));
    return scene.frames;
  },
};

const join: Animation = {
  title: "Look up each name",
  frames() {
    const scene = new Recorder();
    const names: ReadonlyArray<readonly [number, string]> = [[1, "Ana"], [2, "Ben"]];
    const result: Array<readonly [string, number]> = [];
    const show = (caption: string, order = -1, customer = -1, state: State = "focus"): void =>
      scene.step(caption, [
        ...orders({ [order]: state }),
        label("names", "customers", 320, -34),
        ...names.flatMap(([id, name], line) => [cell("id" + line, 280, line * 36, 40, String(id), id === customer ? "compare" : undefined), cell("name" + line, 342, line * 36, 70, name, id === customer ? "compare" : undefined)]),
        label("result", "result", 500, -34),
        ...result.flatMap(([name, price], line) => [cell("result-name" + line, 470, line * 36, 70, name, line === result.length - 1 && customer >= 0 ? "done" : undefined), cell("result-price" + line, 540, line * 36, 60, String(price), line === result.length - 1 && customer >= 0 ? "done" : undefined)]),
      ]);
    show("The names are in a dictionary. Go through the orders once.");
    ORDERS.forEach(([customer, price], position) => {
      const found = names.find(([id]) => id === customer);
      if (found === undefined) {
        show("There is no customer " + customer + ". Skip this order.", position, customer, "wrong");
        return;
      }
      result.push([found[1], price]);
      show("Customer " + customer + " is " + found[1] + ".", position, customer);
    });
    show("Both tables were read only once.");
    return scene.frames;
  },
};

/** Two columns of boxes: the data on the left, and a list on the right. */
function twoColumns(left: string, data: ReadonlyMap<string, number>, right: string, entries: ReadonlyArray<{ text: string; state?: State | undefined }>, states: Record<string, State | undefined> = {}): Shape[] {
  return [
    label("left", left, 0, -34),
    ...[...data].map(([key, value], line) => cell("data-" + key, 0, line * 36, 110, key + " = " + value, states[key])),
    label("right", right, 230, -34),
    ...entries.map(({ text, state }, line) => cell("entry" + line, 230, line * 36, 190, text, state)),
  ];
}

const undo: Animation = {
  title: "Write down the old value before each change",
  frames() {
    const scene = new Recorder();
    const data = new Map([["Ana", 100], ["Ben", 20]]);
    const changes: Array<readonly [string, number | null]> = [];
    const show = (caption: string, states: Record<string, State | undefined> = {}, last?: State): void =>
      scene.step(caption, twoColumns("accounts", data, "written down", changes.map(([key, old], line) => ({ text: key + (old === null ? " did not exist" : " was " + old), state: line === changes.length - 1 ? last : undefined })), states));
    show("A transfer begins.");
    for (const [key, value] of [["Ana", 70], ["Ana", 50], ["Cem", 50]] as const) {
      changes.push([key, data.get(key) ?? null]);
      data.set(key, value);
      show(key + " becomes " + value + ". The old value is written down.", { [key]: "focus" }, "done");
    }
    show("An error! Cem's account is closed. Undo everything, beginning with the last change.", { Cem: "wrong" });
    while (changes.length > 0) {
      const [key, old] = changes[changes.length - 1] as readonly [string, number | null];
      if (old === null) {
        data.delete(key);
      } else {
        data.set(key, old);
      }
      show(old === null ? key + " did not exist before. Remove it." : key + " was " + old + ". Put it back.", { [key]: "done" }, "focus");
      changes.pop();
    }
    show("Everything is as it was before. Nothing is lost.");
    return scene.frames;
  },
};

const log: Animation = {
  title: "Read the diary after the power failure",
  frames() {
    const scene = new Recorder();
    const entries = [["set", 1, "Ana", 50], ["set", 2, "Cem", 7], ["set", 1, "Ben", 70], ["commit", 1], ["set", 2, "Ana", 0]] as const;
    const data = new Map<string, number>();
    const show = (caption: string, states: Record<number, State | undefined>, changed?: string): void =>
      scene.step(caption, twoColumns("data", data, "log on the disk", entries.map((entry, line) => ({ text: entry[0] === "commit" ? "commit " + entry[1] : "transaction " + entry[1] + ": " + entry[2] + " = " + entry[3], state: states[line] })), changed === undefined ? {} : { [changed]: "done" }));
    show("The memory is empty after the power failure. But the log is still there.", {});
    show("First: which transactions are complete? Only 1 has a commit.", { 3: "compare" });
    const faded: Record<number, State | undefined> = { 1: "muted", 4: "muted" };
    show("Nothing of transaction 2 may be visible.", faded);
    entries.forEach((entry, line) => {
      if (entry[0] === "set" && entry[1] === 1) {
        data.set(entry[2], entry[3]);
        show("Execute this change again: " + entry[2] + " = " + entry[3] + ".", { ...faded, [line]: "focus" }, entry[2]);
      }
    });
    show("The data is complete again, without half a transaction.", faded);
    return scene.frames;
  },
};

interface Page {
  id: number;
  keys: number[];
  children: Page[];
}

/** Draws a B-tree. Each key is a box, and the boxes of a node touch each other. */
function pages(root: Page, states: Record<string, State | undefined> = {}): { shapes: Shape[]; links: Link[] } {
  const shapes: Shape[] = [];
  const links: Link[] = [];
  const width = 32;
  let next = 0;
  const visit = (page: Page, depth: number): number => {
    const places = page.children.map((child) => visit(child, depth + 1));
    const size = page.keys.length * width;
    let center = next + size / 2;
    if (places.length === 0) {
      next += size + 28;
    } else {
      center = ((places[0] as number) + (places[places.length - 1] as number)) / 2;
    }
    const name = "page" + page.id;
    shapes.push({ id: name, kind: "slot", x: center, y: depth * 80, width: size + 8, height: 42, text: "", state: states[name] });
    page.keys.forEach((key, position) => shapes.push({ id: "key" + key, kind: "box", x: center + (position - (page.keys.length - 1) / 2) * width, y: depth * 80, width: width - 3, height: 32, text: String(key), state: states["key" + key] ?? states[name] }));
    page.children.forEach((child) => links.push({ id: name + "-" + child.id, from: name, to: "page" + child.id }));
    return center;
  };
  visit(root, 0);
  return { shapes, links };
}

const page = (id: number, keys: number[], children: Page[] = []): Page => ({ id, keys, children });

const contains: Animation = {
  title: "One node per level",
  numbers: { label: "Key", initial: [35], count: [1, 1] },
  frames([wanted = 0]) {
    const scene = new Recorder();
    const root = page(0, [20, 50], [page(1, [5, 10]), page(2, [30, 35, 40]), page(3, [60, 70])]);
    const show = (caption: string, states: Record<string, State | undefined> = {}): void => {
      const { shapes, links } = pages(root, states);
      scene.step(caption, shapes, links);
    };
    show("Is " + wanted + " in the tree? Begin at the root.");
    let current = root;
    for (;;) {
      const position = current.keys.findIndex((key) => key >= wanted);
      const found = current.keys[position];
      if (found === wanted) {
        show("Here it is.", { ["key" + wanted]: "done" });
        break;
      }
      const child = current.children[position < 0 ? current.keys.length : position];
      const where = position < 0 ? "greater than all keys" : "smaller than " + found + (position > 0 ? " and greater than " + current.keys[position - 1] : "");
      const states = { ["page" + current.id]: "compare" as const };
      if (child === undefined) {
        show(wanted + " is not in this node, and there are no children. It is not in the tree.", { ["page" + current.id]: "wrong" });
        break;
      }
      show(wanted + " is " + where + ". Go to this child.", states);
      current = child;
    }
    return scene.frames;
  },
};

const insert: Animation = {
  title: "The tree grows at the top",
  numbers: { label: "Keys from 1 to 99", initial: [30, 10, 50, 20, 40, 60, 70, 80], count: [1, 10] },
  frames(numbers) {
    const scene = new Recorder();
    const keys = [...new Set(numbers.map((number) => (Math.abs(number - 1) % 99) + 1))];
    let created = 0;
    const create = (list: number[], children: Page[] = []): Page => {
      created += 1;
      return page(created, list, children);
    };
    let root = create([]);
    const show = (caption: string, states: Record<string, State | undefined> = {}): void => {
      const { shapes, links } = pages(root, states);
      scene.step(caption, shapes, links);
    };
    const divide = (parent: Page | null, full: Page): void => {
      show("This node has " + full.keys.length + " keys. That is too many.", { ["page" + full.id]: "wrong" });
      const middle = Math.floor(full.keys.length / 2);
      const key = full.keys[middle] as number;
      const right = create(full.keys.splice(middle + 1), full.children.splice(middle + 1));
      full.keys.pop();
      if (parent === null) {
        root = create([key], [full, right]);
        show("It is divided. The middle key " + key + " becomes a new root, and the tree is one level higher.", { ["key" + key]: "done" });
      } else {
        const position = parent.children.indexOf(full);
        parent.keys.splice(position, 0, key);
        parent.children.splice(position + 1, 0, right);
        show("It is divided. The middle key " + key + " moves up to the parent.", { ["key" + key]: "done" });
      }
    };
    const add = (parent: Page | null, current: Page, key: number): void => {
      const position = current.keys.filter((other) => other < key).length;
      const child = current.children[position];
      if (child === undefined) {
        current.keys.splice(position, 0, key);
        show(key + " goes into a leaf.", { ["key" + key]: "focus" });
      } else {
        add(current, child, key);
      }
      if (current.keys.length > 4) {
        divide(parent, current);
      }
    };
    scene.step("A node may have at most 4 keys. Insert " + keys.join(", ") + ".", []);
    for (const key of keys) {
      add(null, root, key);
    }
    show("All leaves have the same depth.");
    return scene.frames;
  },
};

const majority: Animation = {
  title: "The network breaks into two parts",
  frames() {
    const scene = new Recorder();
    const names = ["A", "B", "C", "D", "E"];
    const show = (caption: string, votes: ReadonlyArray<string>, broken: boolean, states: Record<number, State> = {}, notes: ReadonlyArray<string> = []): void =>
      scene.step(caption, [
        ...names.map((name, position): Shape => ({ id: name, kind: "circle", x: position * 84 + (broken && position > 1 ? 70 : 0), y: 0, width: 46, height: 46, text: name, note: votes[position] ?? "", state: states[position] })),
        ...notes.map((note, part) => label("note" + part, note, part === 0 ? 42 : 322, 70)),
        ...(broken ? [label("gap", "⚡", 161, 0)] : []),
      ]);
    show("Five computers want to agree on a color.", [], false);
    show("The connection breaks. Both parts still work, but they cannot see each other.", [], true);
    const votes = ["red", "red", "blue", "blue", "blue"];
    show("A and B want red, the others want blue.", votes, true);
    show("A and B have 2 votes. More than half of 5 would be 3. They must not decide.", votes, true, { 0: "wrong", 1: "wrong" }, ["2 of 5"]);
    show("C, D and E have 3 of 5 votes. This is a majority: the color is blue.", votes, true, { 0: "wrong", 1: "wrong", 2: "done", 3: "done", 4: "done" }, ["2 of 5", "3 of 5"]);
    show("The connection is back. A and B hear of the decision, and accept it.", ["blue", "blue", "blue", "blue", "blue"], false, { 0: "done", 1: "done", 2: "done", 3: "done", 4: "done" });
    return scene.frames;
  },
};

const clock: Animation = {
  title: "Later than both",
  frames() {
    const scene = new Recorder();
    const events: Array<{ lane: number; time: number; x: number }> = [];
    const messages: Array<readonly [number, number]> = [];
    const clocks = [0, 0, 0];
    const show = (caption: string, current = -1): void =>
      scene.step(
        caption,
        [
          ...["A", "B", "C"].map((name, lane) => rowLabel("lane" + lane, "computer " + name, -10, lane * 80)),
          ...events.map(({ lane, time, x }, position): Shape => ({ id: "event" + position, kind: "circle", x, y: lane * 80, width: 34, height: 34, text: String(time), state: position === current ? "focus" : undefined })),
        ],
        messages.map(([from, to]) => ({ id: from + "-" + to, from: "event" + from, to: "event" + to, arrow: true, state: to === current ? "focus" : undefined })),
      );
    const add = (lane: number, x: number, caption: (time: number) => string, from?: number): number => {
      const own = clocks[lane] as number;
      const time = from === undefined ? own + 1 : Math.max(own, (events[from] as { time: number }).time) + 1;
      clocks[lane] = time;
      events.push({ lane, time, x });
      if (from !== undefined) {
        messages.push([from, events.length - 1]);
      }
      show(caption(time), events.length - 1);
      return events.length - 1;
    };
    show("Time goes from the left to the right. All counters begin with 0.");
    add(0, 30, () => "Something happens on A: its counter becomes 1.");
    add(1, 60, () => "Something happens on B: its counter becomes 1, too. Nobody knows which one was first.");
    const first = add(0, 110, () => "A sends a message to B. Its time is 2.");
    const second = add(1, 190, (time) => "B has the counter 1, and the message has 2. The new time is " + time + ".", first);
    const third = add(1, 270, (time) => "B sends a message to C, at the time " + time + ".");
    add(2, 350, (time) => "C had the counter 0. Now its time is " + time + ".", third);
    add(0, 350, (time) => "On A, something else happens: " + time + ". It has nothing to do with the messages to C.");
    show("Along the arrows, the numbers always become larger: a cause has a smaller number than its effect.", second);
    return scene.frames;
  },
};

const merge: Animation = {
  title: "Two computers talk to each other",
  frames() {
    const scene = new Recorder();
    const names = ["Tokyo", "Paris", "Lima"];
    const counts = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
    const show = (caption: string, states: Record<string, State> = {}): void =>
      scene.step(caption, [
        ...names.map((name, column) => label("head" + column, name, column * 80, -40)),
        label("sum", "sum", 260, -40),
        ...counts.flatMap((line, computer): Shape[] => [
          rowLabel("name" + computer, names[computer] + " knows", -44, computer * 50),
          ...line.map((count, column): Shape => ({ id: "count" + computer + column, kind: "box", x: column * 80, y: computer * 50, width: 66, text: String(count), state: states[computer + "" + column] })),
          label("sum" + computer, String(line.reduce((sum, one) => sum + one, 0)), 260, computer * 50),
        ]),
      ]);
    const like = (city: number, count: number): void => {
      (counts[city] as number[])[city] = ((counts[city] as number[])[city] as number) + count;
      show(count + " new likes in " + names[city] + ". The computer there only changes its own number.", { [city + "" + city]: "focus" });
    };
    const talk = (one: number, other: number): void => {
      const merged = (counts[one] as number[]).map((count, column) => Math.max(count, (counts[other] as number[])[column] as number));
      const states: Record<string, State> = {};
      merged.forEach((count, column) => {
        for (const computer of [one, other]) {
          states[computer + "" + column] = (counts[computer] as number[])[column] === count ? "compare" : "done";
        }
      });
      counts[one] = [...merged];
      counts[other] = [...merged];
      show(names[one] + " and " + names[other] + " merge: in each column, the larger number wins.", states);
    };
    show("Each computer has one number for each city.");
    like(0, 7);
    like(1, 2);
    talk(0, 1);
    like(0, 2);
    like(2, 4);
    talk(1, 2);
    talk(0, 1);
    talk(1, 2);
    show("All know the same: " + (counts[0] as number[]).reduce((sum, one) => sum + one, 0) + " likes. Nothing was counted twice.");
    return scene.frames;
  },
};

const ring: Animation = {
  title: "Clockwise to the next computer",
  frames() {
    const scene = new Recorder();
    const at = (place: number, radius: number): [number, number] => ringPlace(place, 100, radius);
    const photos = [5, 20, 33, 42, 48, 61, 90];
    let computers = [10, 35, 70];
    const ownerOf = (place: number): number => computers.find((computer) => computer >= place) ?? (computers[0] as number);
    const show = (caption: string, known: number, current = -1, states: Record<number, State> = {}): void => {
      const shapes: Shape[] = [
        ...computers.map((place): Shape => ({ id: "computer" + place, kind: "box", x: at(place, 150)[0], y: at(place, 150)[1], width: 44, height: 36, text: String(place), state: states[place] ?? "compare" })),
        ...photos.map((place, position): Shape => ({ id: "photo" + place, kind: "circle", x: at(place, 90)[0], y: at(place, 90)[1], width: 30, height: 30, text: String(place), state: position === current ? "focus" : states[place] })),
      ];
      const links = photos.slice(0, known).map((place): Link => ({ id: "link" + place, from: "photo" + place, to: "computer" + ownerOf(place), arrow: true, state: states[place] }));
      scene.step(caption, shapes, links);
    };
    show("Three computers on a ring with the places 0 to 99, and some photos.", 0);
    photos.forEach((place, position) => {
      const computer = ownerOf(place);
      show("The photo at " + place + " goes to the next computer clockwise: " + computer + (computer < place ? ", once around." : "."), position + 1, position);
    });
    computers = [10, 35, 50, 70];
    show("A new computer comes to the place 50.", photos.length, -1, { 50: "done", 42: "done", 48: "done" });
    show("Only the photos between 35 and 50 had to move. All others stay where they are.", photos.length, -1, { 42: "done", 48: "done" });
    return scene.frames;
  },
};

const election: Animation = {
  title: "The first one who asks gets the vote",
  frames() {
    const scene = new Recorder();
    const names = ["A", "B", "C", "D", "E"];
    const votes = new Map<number, number>();
    const show = (caption: string, options: { states?: Record<number, State>; round?: number; asking?: ReadonlyArray<readonly [number, number, State]> } = {}): void => {
      const shapes = names.map((name, position): Shape => {
        const [x, y] = ringPlace(position, names.length, 120);
        const vote = votes.get(position);
        return { id: name, kind: "circle", x, y, width: 46, height: 46, text: name, note: vote === undefined ? "no vote" : "votes for " + names[vote], noteAbove: y < 0, state: options.states?.[position] };
      });
      const links = (options.asking ?? []).map(([from, to, state]): Link => ({ id: from + "-" + to, from: names[from] as string, to: names[to] as string, arrow: true, state }));
      scene.step(caption, [...shapes, label("round", "election " + (options.round ?? 1), 0, 0)], links);
    };
    show("The leader has failed. Nobody has voted in the new election yet.", { states: { 4: "wrong" } });
    votes.set(0, 0);
    show("A wants to be the leader, and votes for itself.", { states: { 0: "focus", 4: "wrong" } });
    votes.set(2, 2);
    show("C has the same idea at nearly the same time.", { states: { 0: "focus", 2: "focus", 4: "wrong" } });
    votes.set(1, 0);
    show("A asks B first, and gets its vote.", { states: { 0: "focus", 1: "done", 4: "wrong" }, asking: [[0, 1, "done"]] });
    show("Then C asks B. But B has already voted: no.", { states: { 2: "focus", 1: "wrong", 4: "wrong" }, asking: [[2, 1, "wrong"]] });
    votes.set(3, 0);
    show("A also gets the vote of D.", { states: { 0: "focus", 3: "done", 4: "wrong" }, asking: [[0, 3, "done"]] });
    show("A has 3 of 5 votes. This is a majority: A is the new leader.", { states: { 0: "done", 4: "wrong" } });
    return scene.frames;
  },
};

export const dataAnimations: Record<string, Animation> = {
  "database-index": index,
  "database-range": range,
  "database-join": join,
  "database-undo": undo,
  "database-log": log,
  "btree-contains": contains,
  "btree-insert": insert,
  "distributed-majority": majority,
  "distributed-clock": clock,
  "distributed-merge": merge,
  "distributed-ring": ring,
  "distributed-election": election,
};
