/** Animations for the topic "Union-find". */
import { graph, type GraphEdge } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const COLUMN = 46;
const LEVEL = 62;

/** Draws the trees that a list of parents describes, side by side. */
function forest(parents: number[], states: Record<number, State | undefined> = {}, notes: Record<number, string> = {}): { shapes: Shape[]; links: Link[] } {
  const shapes: Shape[] = [];
  const links: Link[] = [];
  let column = 0;
  const visit = (element: number, depth: number): number => {
    const children = parents.map((_, child) => child).filter((child) => parents[child] === element && child !== element);
    const places = children.map((child) => {
      links.push({ id: "up" + child, from: "element" + child, to: "element" + element, arrow: true });
      return visit(child, depth + 1);
    });
    let x = column * COLUMN;
    if (places.length === 0) {
      column += 1;
    } else {
      x = ((places[0] as number) + (places[places.length - 1] as number)) / 2;
    }
    shapes.push({ id: "element" + element, kind: "circle", x, y: depth * LEVEL, text: String(element), state: states[element], note: notes[element], noteAbove: true });
    return x;
  };
  parents.forEach((parent, element) => {
    if (parent === element) {
      visit(element, 0);
      column += 0.4;
    }
  });
  return { shapes, links };
}

function wayToRoot(parents: number[], element: number): number[] {
  const way = [element];
  while (parents[way[way.length - 1] as number] !== way[way.length - 1]) {
    way.push(parents[way[way.length - 1] as number] as number);
  }
  return way;
}

/** Shows a step with the trees. */
function show(scene: Recorder, caption: string, parents: number[], states: Record<number, State | undefined> = {}, notes: Record<number, string> = {}): void {
  const { shapes, links } = forest(parents, states, notes);
  scene.step(caption, shapes, links);
}

const find: Animation = {
  title: "From parent to parent",
  frames() {
    const scene = new Recorder();
    const parents = [1, 1, 1, 2, 5, 5];
    show(scene, "Each element points to its parent. The elements at the top are the roots.", parents);
    for (const element of [3, 0, 4]) {
      const way = wayToRoot(parents, element);
      way.forEach((current, index) => {
        const states = Object.fromEntries(way.slice(0, index).map((passed) => [passed, "compare" as const]));
        const isRoot = index === way.length - 1;
        const beginning = index === 0 ? "find(" + element + "): start at " + element + ". " : "";
        show(
          scene,
          beginning + (isRoot ? current + " is its own parent, so it is the root. The result is " + current + "." : "The parent of " + current + " is " + parents[current] + ". Go on."),
          parents,
          { ...states, [current]: isRoot ? "done" : "focus" },
        );
      });
    }
    show(scene, "3 and 0 have the same root, so they are in the same group. 4 is in another one.", parents, { 3: "done", 0: "done", 1: "done", 4: "wrong", 5: "wrong" });
    return scene.frames;
  },
};

const union: Animation = {
  title: "Uniting groups",
  frames() {
    const scene = new Recorder();
    const parents = [0, 1, 2, 3, 4, 5];
    show(scene, "At first, each element is a group of its own.", parents);
    for (const [a, b] of [[0, 1], [2, 3], [4, 5], [1, 3], [0, 3], [2, 5]] as const) {
      const [rootA, rootB] = [wayToRoot(parents, a), wayToRoot(parents, b)].map((way) => way[way.length - 1] as number) as [number, number];
      show(scene, "union(" + a + ", " + b + "): the roots are " + rootA + " and " + rootB + ".", parents, { [a]: "compare", [b]: "compare", [rootA]: "focus", [rootB]: "focus" });
      if (rootA === rootB) {
        show(scene, "Both have the same root, so they are in the same group already. Nothing changes.", parents, { [rootA]: "wrong" });
        continue;
      }
      parents[rootB] = rootA;
      show(scene, rootA + " becomes the parent of " + rootB + ". The whole tree of " + rootB + " comes with it.", parents, { [rootA]: "focus", [rootB]: "done" });
    }
    return scene.frames;
  },
};

const unionBySize: Animation = {
  title: "The smaller tree goes below the larger one",
  frames() {
    const scene = new Recorder();
    const parents = [0, 1, 2, 3, 4, 5, 6, 7];
    const sizes = parents.map(() => 1);
    const notes = (): Record<number, string> => Object.fromEntries(parents.flatMap((parent, element) => (parent === element ? [[element, "size " + sizes[element]]] : [])));
    show(scene, "Each root knows how many elements its tree has.", parents, {}, notes());
    for (const [a, b] of [[1, 0], [2, 1], [3, 2], [5, 4], [6, 5], [6, 3], [7, 6]] as const) {
      let [large, small] = [wayToRoot(parents, a), wayToRoot(parents, b)].map((way) => way[way.length - 1] as number) as [number, number];
      const same = sizes[large] === sizes[small];
      if ((sizes[large] as number) < (sizes[small] as number)) {
        [large, small] = [small, large];
      }
      show(
        scene,
        "Unite the groups of " + a + " and " + b + ". Their roots are " + large + " and " + small + ", with the sizes " + sizes[large] + " and " + sizes[small] + ".",
        parents,
        { [large]: "focus", [small]: "compare" },
        notes(),
      );
      parents[small] = large;
      sizes[large] = (sizes[large] as number) + (sizes[small] as number);
      show(scene, (same ? "The sizes are equal. " : "The tree of " + small + " is smaller. ") + "Attach " + small + " to " + large + ".", parents, { [large]: "focus", [small]: "done" }, notes());
    }
    show(scene, "Eight elements, and nobody is more than two steps from the root.", parents, {}, notes());
    return scene.frames;
  },
};

const pathCompression: Animation = {
  title: "Shortening the way",
  frames() {
    const scene = new Recorder();
    const parents = [0, 0, 1, 2, 3, 3];
    show(scene, "find_and_shorten(4) in a tree that is nearly a chain.", parents, { 4: "focus" });
    const way = wayToRoot(parents, 4);
    way.forEach((current, index) => {
      if (index > 0) {
        show(scene, "First round: go up to " + current + (current === 0 ? ". This is the root." : "."), parents, {
          ...Object.fromEntries(way.slice(0, index).map((passed) => [passed, "compare" as const])),
          [current]: current === 0 ? "done" : "focus",
        });
      }
    });
    for (const element of way.slice(0, -2)) {
      const old = parents[element] as number;
      parents[element] = 0;
      show(scene, "Second round: " + element + " gets the root as its parent. Then go on with the old parent, " + old + ".", parents, { 0: "done", [element]: "focus", [old]: "compare" });
    }
    show(scene, "From now on, the way from 4, 3 and 2 takes one step. 5 profits as well: its parent is 3.", parents, { 0: "done" });
    return scene.frames;
  },
};

const kruskal: Animation = {
  title: "Buying the cheapest cables",
  frames() {
    const scene = new Recorder();
    const places = [[0, 0], [130, -20], [60, 110], [210, 90], [300, -10], [330, 120]] as const;
    const edges: GraphEdge[] = [
      { from: 0, to: 1, weight: 4 },
      { from: 0, to: 2, weight: 2 },
      { from: 1, to: 2, weight: 1 },
      { from: 1, to: 3, weight: 5 },
      { from: 2, to: 3, weight: 8 },
      { from: 1, to: 4, weight: 7 },
      { from: 3, to: 4, weight: 3 },
      { from: 3, to: 5, weight: 9 },
      { from: 4, to: 5, weight: 6 },
    ];
    const linkStates: Record<string, State> = {};
    const step = (caption: string, states: Record<number, State | undefined> = {}): void => {
      const { shapes, links } = graph(places, edges, { linkStates, states });
      scene.step(caption, shapes, links);
    };
    step("Which cables connect all houses for the lowest price?");
    const parents = places.map((_, index) => index);
    let total = 0;
    for (const { from, to, weight = 0 } of [...edges].sort((a, b) => (a.weight ?? 0) - (b.weight ?? 0))) {
      const id = from + "-" + to;
      const [rootA, rootB] = [from, to].map((node) => wayToRoot(parents, node).pop() as number) as [number, number];
      linkStates[id] = "focus";
      step("The next cheapest cable costs " + weight + " and connects " + from + " and " + to + ".", { [from]: "compare", [to]: "compare" });
      if (rootA === rootB) {
        linkStates[id] = "muted";
        step(from + " and " + to + " are connected already. This cable would close a circle, so leave it out.");
      } else {
        parents[rootB] = rootA;
        total += weight;
        linkStates[id] = "done";
        step("They are in different groups, so buy it. The total is " + total + ".");
      }
    }
    step("All houses are connected, for a price of " + total + ".", Object.fromEntries(places.map((_, index) => [index, "done" as const])));
    return scene.frames;
  },
};

const maze: Animation = {
  title: "Opening walls in a random order",
  numbers: { label: "A number for the random order", initial: [7], count: [1, 1] },
  frames([seed = 1]) {
    const scene = new Recorder();
    const [width, height, size] = [5, 4, 48];
    const parents = Array.from({ length: width * height }, (_, cell) => cell);
    const walls: Array<[number, number]> = [];
    for (let cell = 0; cell < parents.length; cell += 1) {
      if (cell % width < width - 1) {
        walls.push([cell, cell + 1]);
      }
      if (cell + width < parents.length) {
        walls.push([cell, cell + width]);
      }
    }
    let state = Math.abs(seed) + 1;
    for (let last = walls.length - 1; last > 0; last -= 1) {
      state = (state * 1103515245 + 12345) % 2 ** 31;
      const other = Math.floor(state / 65536) % (last + 1);
      const wall = walls[last] as [number, number];
      walls[last] = walls[other] as [number, number];
      walls[other] = wall;
    }
    const opened = new Set<string>();
    const center = (cell: number): [number, number] => [(cell % width) * size, Math.floor(cell / width) * size];
    const step = (caption: string, focus?: [number, number], decision?: State): void => {
      const cells: Shape[] = parents.map((_, cell) => {
        const [x, y] = center(cell);
        const group = wayToRoot(parents, cell).pop() as number;
        const inFocus = focus !== undefined && focus.some((one) => (wayToRoot(parents, one).pop() as number) === group);
        return { id: "cell" + cell, kind: "text", x, y, text: String(group), state: inFocus ? "focus" : undefined };
      });
      const shapes: Shape[] = walls
        .filter(([a, b]) => !opened.has(a + "-" + b))
        .map(([a, b]) => {
          const [[ax, ay], [bx, by]] = [center(a), center(b)];
          const vertical = b === a + 1;
          const isFocus = focus !== undefined && focus[0] === a && focus[1] === b;
          return {
            id: "wall" + a + "-" + b,
            kind: "box",
            x: (ax + bx) / 2,
            y: (ay + by) / 2,
            text: "",
            width: vertical ? 3 : size,
            height: vertical ? size : 3,
            state: isFocus ? decision : undefined,
          };
        });
      const [right, bottom] = [(width - 1) * size, (height - 1) * size];
      const outer: Array<[number, number, number, number]> = [
        [right / 2, -size / 2, width * size, 3],
        [right / 2, bottom + size / 2, width * size, 3],
        [-size / 2, bottom / 2, 3, height * size],
        [right + size / 2, bottom / 2, 3, height * size],
      ];
      outer.forEach(([x, y, w, h], index) => shapes.push({ id: "outer" + index, kind: "box", x, y, text: "", width: w, height: h }));
      scene.step(caption, [...cells, ...shapes]);
    };
    step("All walls are closed. The number in a cell says to which group it belongs.");
    for (const [a, b] of walls) {
      const [rootA, rootB] = [a, b].map((cell) => wayToRoot(parents, cell).pop() as number) as [number, number];
      if (rootA === rootB) {
        step("Both sides of this wall belong to group " + rootA + ", so there is a way already. The wall stays.", [a, b], "wrong");
      } else {
        step("This wall separates the groups " + rootA + " and " + rootB + ".", [a, b], "done");
        parents[rootB] = rootA;
        opened.add(a + "-" + b);
        step("Open it. The two groups are one now.", [a, b]);
      }
    }
    step("All cells are in the same group. There is exactly one way between any two of them.");
    return scene.frames;
  },
};

export const unionFindAnimations: Record<string, Animation> = {
  "union-find-find": find,
  "union-find-union": union,
  "union-by-size": unionBySize,
  "path-compression": pathCompression,
  kruskal,
  "generate-maze": maze,
};
