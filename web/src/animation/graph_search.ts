/** Animations for the topic "Graph search". */
import { graph, SLOT, type GraphEdge } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

type Places = ReadonlyArray<readonly [x: number, y: number]>;

/** Edges from a short notation: "0-1 1-2". */
function edgesOf(text: string): GraphEdge[] {
  return text.split(" ").map((edge) => {
    const [from, to] = edge.split("-").map(Number) as [number, number];
    return { from, to };
  });
}

/** A graph, and a row of nodes below it, e.g. a queue. */
class GraphScene extends Recorder {
  readonly states: Record<number, State | undefined> = {};
  readonly linkStates: Record<string, State | undefined> = {};
  readonly notes: Array<string | undefined>;
  /** The nodes in the row, and the name of the row. */
  waiting: number[] = [];

  constructor(
    readonly places: Places,
    readonly edges: GraphEdge[],
    private readonly options: { directed?: boolean; row?: string; names?: string[] } = {},
  ) {
    super();
    this.notes = places.map(() => undefined);
  }

  neighbors(node: number): number[] {
    const both = this.options.directed === true ? [] : this.edges.filter(({ to }) => to === node).map(({ from }) => from);
    return [...this.edges.filter(({ from }) => from === node).map(({ to }) => to), ...both].sort((a, b) => a - b);
  }

  /** Colors the edge between two nodes. */
  mark(from: number, to: number, state: State | undefined): void {
    const known = this.edges.some((edge) => edge.from === from && edge.to === to);
    this.linkStates[known ? from + "-" + to : to + "-" + from] = state;
  }

  show(caption: string): void {
    const { directed = false, row, names } = this.options;
    const { shapes, links } = graph(this.places, this.edges, { directed, states: this.states, linkStates: this.linkStates, notes: this.notes, names });
    const wide = names === undefined ? shapes : shapes.map((shape): Shape => ({ ...shape, kind: "box", width: 74, height: 32 }));
    const bottom = Math.max(...this.places.map(([, y]) => y)) + 80;
    const below: Shape[] =
      row === undefined
        ? []
        : [
            { id: "row-name", kind: "text", x: 0, y: bottom, text: row },
            ...this.waiting.map((node, index): Shape => ({
              id: "waiting" + node,
              kind: "box",
              x: 70 + index * (names === undefined ? SLOT : 82),
              y: bottom,
              text: names?.[node] ?? String(node),
              width: names === undefined ? 34 : 74,
              height: 32,
            })),
          ];
    this.step(caption, [...wide, ...below], links as Link[]);
  }
}

const PLACES: Places = [
  [0, 60],
  [90, 0],
  [90, 120],
  [180, 0],
  [180, 120],
  [270, 60],
  [360, 60],
];
const EDGES = "0-1 0-2 1-3 1-4 2-4 3-5 4-5 5-6";

const depthFirst: Animation = {
  title: "Depth-first search from 0",
  frames() {
    const scene = new GraphScene(PLACES, edgesOf(EDGES), { row: "way" });
    const order: number[] = [];
    scene.show("All nodes are new. The row below will show the way from the start to the current node.");
    const visit = (node: number): void => {
      order.push(node);
      scene.waiting.push(node);
      scene.states[node] = "focus";
      scene.show("Visit " + node + ". Order so far: " + order.join(", ") + ".");
      for (const neighbor of scene.neighbors(node)) {
        if (order.includes(neighbor)) {
          continue;
        }
        scene.mark(node, neighbor, "focus");
        scene.states[node] = "compare";
        visit(neighbor);
        scene.states[node] = "focus";
        scene.show("Back at " + node + ". Is there another neighbor that is new?");
      }
      scene.states[node] = "done";
      scene.show(node + " has no new neighbors" + (scene.waiting.length > 1 ? ". Go back." : " anymore. The search is finished."));
      scene.waiting.pop();
    };
    visit(0);
    return scene.frames;
  },
};

function waves(title: string, withDistances: boolean): Animation {
  return {
    title,
    frames() {
      const scene = new GraphScene(PLACES, edgesOf(EDGES), { row: "queue" });
      const distances: Record<number, number> = { 0: 0 };
      const note = (node: number): void => {
        scene.notes[node] = withDistances ? "distance " + distances[node] : undefined;
      };
      scene.waiting = [0];
      scene.states[0] = "compare";
      note(0);
      scene.show(withDistances ? "The distance of the start is 0. It joins the queue." : "The start joins the queue.");
      while (scene.waiting.length > 0) {
        const node = scene.waiting[0] as number;
        scene.waiting = scene.waiting.slice(1);
        scene.states[node] = "focus";
        scene.show("Take " + node + " from the front of the queue.");
        const found = scene.neighbors(node).filter((neighbor) => !(neighbor in distances));
        for (const neighbor of found) {
          distances[neighbor] = (distances[node] as number) + 1;
          note(neighbor);
          scene.states[neighbor] = "compare";
          scene.mark(node, neighbor, "focus");
          scene.waiting.push(neighbor);
        }
        if (found.length > 0) {
          const names = found.join(" and ");
          scene.show(
            withDistances
              ? names + (found.length > 1 ? " are" : " is") + " new. Distance: " + distances[node] + " + 1 = " + distances[found[0] as number] + "."
              : names + (found.length > 1 ? " are" : " is") + " new. " + (found.length > 1 ? "Mark them and add them" : "Mark it and add it") + " at the back.",
          );
        } else {
          scene.show("All neighbors of " + node + " have been found already.");
        }
        scene.states[node] = "done";
      }
      scene.show("The queue is empty. The colored edges show from where each node was found.");
      return scene.frames;
    },
  };
}

const PARTS: Places = [
  [0, 0],
  [80, 0],
  [40, 80],
  [170, 0],
  [170, 80],
  [260, 40],
  [350, 0],
  [350, 80],
];

const components: Animation = {
  title: "Finding the parts of a graph",
  frames() {
    const scene = new GraphScene(PARTS, edgesOf("0-1 1-2 3-4 6-7"));
    scene.show("Go through all nodes. Each one that is still new begins another component.");
    let count = 0;
    PARTS.forEach((_, start) => {
      if (scene.notes[start] !== undefined) {
        scene.show(start + " belongs to a component already.");
        return;
      }
      const nodes = [start];
      for (const node of nodes) {
        nodes.push(...scene.neighbors(node).filter((neighbor) => !nodes.includes(neighbor)));
      }
      scene.states[start] = "focus";
      scene.show(start + " is new. Start a search here.");
      for (const node of nodes) {
        scene.notes[node] = "part " + count;
        scene.states[node] = "done";
        scene.neighbors(node).forEach((neighbor) => scene.mark(node, neighbor, "done"));
      }
      scene.show("The search finds " + nodes.sort((a, b) => a - b).join(", ") + ". This is component " + count + ".");
      count += 1;
    });
    scene.show("The graph has " + count + " components.");
    return scene.frames;
  },
};

const twoGroups: Animation = {
  title: "Dividing a class into two groups",
  frames() {
    const frames = [];
    const even: Places = [[0, 60], [90, 0], [90, 120], [180, 60], [270, 60], [360, 60]];
    const odd: Places = [[0, 60], [90, 0], [90, 120], [200, 0], [200, 120]];
    for (const [places, edges] of [[even, "0-1 0-2 1-3 2-3 3-4 4-5"], [odd, "0-1 0-2 1-3 2-4 3-4"]] as const) {
      const scene = new GraphScene(places, edgesOf(edges), { row: "queue" });
      const groups: Record<number, number> = { 0: 0 };
      const put = (node: number): void => {
        scene.notes[node] = "group " + groups[node];
        scene.states[node] = groups[node] === 0 ? "focus" : "compare";
      };
      put(0);
      scene.waiting = [0];
      scene.show("Put 0 into group 0.");
      let possible = true;
      while (possible && scene.waiting.length > 0) {
        const node = scene.waiting[0] as number;
        scene.waiting = scene.waiting.slice(1);
        const found: number[] = [];
        for (const neighbor of scene.neighbors(node)) {
          if (!(neighbor in groups)) {
            groups[neighbor] = 1 - (groups[node] as number);
            put(neighbor);
            scene.waiting.push(neighbor);
            found.push(neighbor);
          } else if (groups[neighbor] === groups[node]) {
            scene.mark(node, neighbor, "wrong");
            scene.states[node] = scene.states[neighbor] = "wrong";
            scene.show(node + " and " + neighbor + " are neighbors, but both must be in group " + groups[node] + ". It is impossible.");
            possible = false;
            break;
          }
        }
        if (possible) {
          scene.show(found.length > 0 ? "The neighbors of " + node + " must be in the other group, " + (1 - (groups[node] as number)) + "." : "All neighbors of " + node + " are in the other group already. Good.");
        }
      }
      if (possible) {
        scene.show("It is possible. No edge connects two nodes of the same group.");
      }
      frames.push(...scene.frames);
    }
    return frames;
  },
};

const hasCycle: Animation = {
  title: "Looking for a cycle",
  frames() {
    const places: Places = [
      [0, 60],
      [100, 0],
      [100, 120],
      [200, 60],
      [300, 0],
      [300, 120],
    ];
    const scene = new GraphScene(places, edgesOf("0-1 0-2 1-3 2-3 3-5 4-3 5-4"), { directed: true, row: "way" });
    const status = (node: number, state: "active" | "done"): void => {
      scene.notes[node] = state;
      scene.states[node] = state === "active" ? "compare" : "done";
    };
    places.forEach((_, node) => {
      scene.notes[node] = "new";
    });
    scene.show("All nodes are new.");
    const visit = (node: number): boolean => {
      status(node, "active");
      scene.waiting.push(node);
      scene.show("Visit " + node + ". It is active until everything behind it has been visited.");
      for (const neighbor of scene.neighbors(node)) {
        if (scene.notes[neighbor] === "active") {
          scene.mark(node, neighbor, "wrong");
          scene.states[neighbor] = scene.states[node] = "wrong";
          scene.show("The edge leads to " + neighbor + ", which is active. The way from " + neighbor + " to " + node + " and back is a cycle!");
          return true;
        }
        if (scene.notes[neighbor] === "new" && visit(neighbor)) {
          return true;
        }
      }
      status(node, "done");
      scene.waiting.pop();
      scene.show(node + " is done. There is no cycle behind it.");
      return false;
    };
    visit(0);
    return scene.frames;
  },
};

const topologicalOrder: Animation = {
  title: "Getting dressed in the right order",
  frames() {
    const names = ["socks", "trousers", "shirt", "shoes", "belt", "jacket"];
    const places: Places = [
      [0, 0],
      [0, 80],
      [0, 160],
      [160, 0],
      [160, 80],
      [320, 100],
    ];
    const scene = new GraphScene(places, edgesOf("0-3 1-3 1-4 2-4 4-5 2-5"), { directed: true, names, row: "ready" });
    const waiting = places.map((_, node) => scene.edges.filter(({ to }) => to === node).length);
    const order: number[] = [];
    const write = (): void =>
      waiting.forEach((count, node) => {
        scene.notes[node] = order.includes(node) ? "number " + (order.indexOf(node) + 1) : "waits for " + count;
      });
    write();
    scene.show("An edge means: this has to happen before that. Count for how many things each one has to wait.");
    scene.waiting = places.map((_, node) => node).filter((node) => waiting[node] === 0);
    scene.waiting.forEach((node) => {
      scene.states[node] = "compare";
    });
    scene.show("These things have to wait for nothing. They are ready.");
    while (scene.waiting.length > 0) {
      const node = scene.waiting[0] as number;
      scene.waiting = scene.waiting.slice(1);
      order.push(node);
      scene.states[node] = "done";
      const ready: string[] = [];
      for (const neighbor of scene.neighbors(node)) {
        waiting[neighbor] = (waiting[neighbor] as number) - 1;
        scene.mark(node, neighbor, "muted");
        if (waiting[neighbor] === 0) {
          scene.waiting.push(neighbor);
          scene.states[neighbor] = "compare";
          ready.push(names[neighbor] as string);
        }
      }
      write();
      scene.show("Take " + names[node] + " and cross out its edges." + (ready.length > 0 ? " Now ready, too: " + ready.join(" and ") + "." : ""));
    }
    scene.show("The order is " + order.map((node) => names[node]).join(", ") + ".");
    return scene.frames;
  },
};

export const graphSearchAnimations: Record<string, Animation> = {
  "depth-first": depthFirst,
  "breadth-first": waves("Breadth-first search from 0", false),
  distances: waves("The distances from 0", true),
  components,
  "two-groups": twoGroups,
  "has-cycle": hasCycle,
  "topological-order": topologicalOrder,
};
