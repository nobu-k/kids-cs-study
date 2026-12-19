/** Animations for the topic "Shortest paths". */
import { graph, table, type GraphEdge } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

interface Edge extends GraphEdge {
  weight: number;
}

type Places = ReadonlyArray<readonly [x: number, y: number]>;

/** Edges from a short notation: "0>1:7" is an edge from 0 to 1 with the weight 7. */
function edgesOf(text: string): Edge[] {
  return text.split(" ").map((edge) => {
    const [from, to, weight] = edge.split(/[>:]/).map(Number) as [number, number, number];
    return { from, to, weight };
  });
}

/** A graph with the best distances that are known so far. */
class DistanceScene extends Recorder {
  readonly distances: Array<number | null>;
  readonly states: Record<number, State | undefined> = {};
  readonly linkStates: Record<string, State | undefined> = {};

  constructor(
    readonly places: Places,
    readonly edges: Edge[],
  ) {
    super();
    this.distances = places.map(() => null);
  }

  show(caption: string, others: Shape[] = []): void {
    const { shapes, links } = graph(this.places, this.edges, {
      directed: true,
      states: this.states,
      linkStates: this.linkStates,
      notes: this.distances.map((distance) => (distance === null ? "?" : String(distance))),
    });
    this.step(caption, [...shapes, ...others], links as Link[]);
  }

  /** Relaxes an edge. Returns a sentence about it, and whether the distance got better. */
  relax({ from, to, weight }: Edge): [text: string, improved: boolean] {
    const distance = this.distances[from];
    if (distance === null || distance === undefined) {
      return [from + " has not been reached yet. Its edge to " + to + " does not help.", false];
    }
    const old = this.distances[to];
    const sum = distance + (weight < 0 ? " - " + -weight : " + " + weight) + " = " + (distance + weight);
    if (old !== null && old !== undefined && old <= distance + weight) {
      return ["To " + to + " through " + from + ": " + sum + ". This is not better than " + old + ".", false];
    }
    this.distances[to] = distance + weight;
    return ["To " + to + " through " + from + ": " + sum + (old === null ? ". This is the first way to " + to + "." : ". This is better than " + old + "."), true];
  }
}

const relax: Animation = {
  title: "Three edges to the same node",
  frames() {
    const places: Places = [
      [0, 0],
      [0, 80],
      [0, 160],
      [180, 80],
    ];
    const scene = new DistanceScene(places, edgesOf("0>3:3 1>3:4 2>3:9"));
    scene.distances.splice(0, 3, 5, 2, 4);
    scene.show("The number below a node is the best distance from the start that is known so far. 3 has not been reached yet.");
    for (const edge of scene.edges) {
      const key = edge.from + "-" + edge.to;
      scene.linkStates[key] = "focus";
      const [text, improved] = scene.relax(edge);
      scene.states[3] = improved ? "done" : "compare";
      scene.show(text);
      scene.linkStates[key] = undefined;
    }
    scene.show("The best distance of 3 is 6.");
    return scene.frames;
  },
};

const PLACES: Places = [
  [0, 60],
  [120, 0],
  [120, 120],
  [240, 0],
  [240, 120],
  [360, 60],
];

const dijkstra: Animation = {
  title: "Dijkstra's algorithm from 0",
  frames() {
    const scene = new DistanceScene(PLACES, edgesOf("0>1:7 0>2:2 2>1:3 1>3:4 2>4:8 1>4:1 3>5:2 4>5:3"));
    let heap: Array<[distance: number, node: number, id: number]> = [[0, 0, 0]];
    let created = 1;
    const show = (caption: string): void => {
      heap.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
      scene.show(caption, [
        { id: "heap-name", kind: "text", x: 0, y: 205, text: "heap" },
        ...heap.map(([distance, node, id], index): Shape => ({
          id: "pair" + id,
          kind: "box",
          x: 70 + index * 92,
          y: 205,
          text: distance + " to " + node,
          width: 84,
          height: 32,
          state: distance > (scene.distances[node] as number) ? "muted" : undefined,
        })),
      ]);
    };
    scene.distances[0] = 0;
    scene.states[0] = "compare";
    show("The distance of the start is 0. The heap contains it.");
    while (heap.length > 0) {
      const [distance, node] = heap[0] as [number, number, number];
      heap = heap.slice(1);
      if (distance > (scene.distances[node] as number)) {
        show("Take " + distance + " to " + node + ". This is outdated: " + node + " has the distance " + scene.distances[node] + " already. Ignore it.");
        continue;
      }
      scene.states[node] = "focus";
      show("Take " + distance + " to " + node + ". It is the nearest one, so this distance is final.");
      for (const edge of scene.edges.filter(({ from }) => from === node)) {
        const key = edge.from + "-" + edge.to;
        const before = scene.linkStates[key];
        scene.linkStates[key] = "focus";
        const [text, improved] = scene.relax(edge);
        if (improved) {
          scene.states[edge.to] = "compare";
          heap.push([scene.distances[edge.to] as number, edge.to, created]);
          created += 1;
          scene.edges.filter(({ to }) => to === edge.to).forEach(({ from, to }) => {
            scene.linkStates[from + "-" + to] = undefined;
          });
          scene.linkStates[key] = "focus";
        }
        show(text);
        scene.linkStates[key] = improved ? "done" : before;
      }
      scene.states[node] = "done";
    }
    show("The heap is empty. The green edges are the shortest ways from 0.");
    return scene.frames;
  },
};

const bellmanFord: Animation = {
  title: "The Bellman-Ford algorithm from 0",
  frames() {
    const places: Places = [
      [0, 60],
      [130, 0],
      [130, 120],
      [260, 60],
    ];
    const scene = new DistanceScene(places, edgesOf("0>1:6 0>2:5 1>3:2 2>1:-3"));
    scene.distances[0] = 0;
    scene.show("There are 4 nodes, so 3 rounds are enough. Each round relaxes all edges.");
    for (let round = 1; round < places.length; round += 1) {
      for (const edge of scene.edges) {
        const key = edge.from + "-" + edge.to;
        scene.linkStates[key] = "focus";
        const [text, improved] = scene.relax(edge);
        scene.states[edge.to] = improved ? "done" : "compare";
        scene.show("Round " + round + ". " + text);
        scene.linkStates[key] = scene.states[edge.to] = undefined;
      }
    }
    scene.show("The shortest way to 3 goes through 2 and 1. It has three edges, and its length is 5 - 3 + 2 = 4.");
    return scene.frames;
  },
};

const GRID = ["S......", "...#...", "...#..G", "...#...", "......."];

const aStar: Animation = {
  title: "Dijkstra's algorithm and A*",
  frames() {
    const [height, width] = [GRID.length, (GRID[0] as string).length];
    const goal = [2, 6] as const;
    const frames = [];
    for (const withEstimate of [false, true]) {
      const scene = new Recorder();
      const distances: Record<string, number> = { "0-0": 0 };
      const previous: Record<string, string> = {};
      const visited = new Set<string>();
      const estimate = (r: number, c: number): number => (withEstimate ? Math.abs(r - goal[0]) + Math.abs(c - goal[1]) : 0);
      let way: string[] = [];
      const show = (caption: string, current = ""): void => {
        const states: Record<string, State> = {};
        const cells = [...GRID].map((line, r) =>
          [...line].map((sign, c) => {
            const key = r + "-" + c;
            states[key] = sign === "#" ? "wrong" : way.includes(key) ? "done" : key === current ? "focus" : visited.has(key) ? "compare" : "muted";
            const distance = distances[key];
            return sign === "#" ? "" : sign === "G" && !visited.has(key) ? "G" : distance === undefined ? "" : String(distance + estimate(r, c));
          }),
        );
        scene.step(caption, table(cells, { states: states, cellSize: 40 }));
      };
      show(withEstimate ? "A*: the numbers are the distance from the start plus the estimate to the goal G. The red cells are a wall." : "Dijkstra's algorithm: the numbers are the distances from the start. The red cells are a wall.");
      for (;;) {
        const open = Object.keys(distances).filter((key) => !visited.has(key));
        const value = (key: string): number => {
          const [r, c] = key.split("-").map(Number) as [number, number];
          // Among equal sums, prefer the cell that is nearer to the goal.
          return (distances[key] as number) + estimate(r, c) + estimate(r, c) / 1000;
        };
        const next = open.sort((a, b) => value(a) - value(b))[0] as string;
        visited.add(next);
        const [r, c] = next.split("-").map(Number) as [number, number];
        for (const [a, b] of [[r - 1, c], [r, c + 1], [r + 1, c], [r, c - 1]] as const) {
          const key = a + "-" + b;
          if (a >= 0 && a < height && b >= 0 && b < width && GRID[a]?.[b] !== "#" && !(key in distances)) {
            distances[key] = (distances[next] as number) + 1;
            previous[key] = next;
          }
        }
        if (next === goal.join("-")) {
          break;
        }
        show("Take the cell with the smallest number. Visited: " + visited.size + ".", next);
      }
      for (let key: string | undefined = goal.join("-"); key !== undefined; key = previous[key]) {
        way = [key, ...way];
      }
      show((withEstimate ? "A*" : "Dijkstra's algorithm") + " has arrived at the goal. The way has " + (way.length - 1) + " steps, and " + visited.size + " cells were visited.");
      frames.push(...scene.frames);
    }
    return frames;
  },
};

const allDistances: Animation = {
  title: "One stopover after the other",
  frames() {
    const scene = new Recorder();
    const places: Places = [
      [0, 0],
      [130, 0],
      [0, 130],
      [130, 130],
    ];
    const edges = edgesOf("0>1:3 1>3:1 2>0:2 2>3:9 3>2:4");
    const distances: Array<Array<number | null>> = places.map((_, a) => places.map((_, b) => (a === b ? 0 : null)));
    for (const { from, to, weight } of edges) {
      (distances[from] as Array<number | null>)[to] = weight;
    }
    const names = places.map((_, node) => String(node));
    const show = (caption: string, stopover: number, states: Record<string, State> = {}): void => {
      const { shapes, links } = graph(places, edges, { directed: true, states: { [stopover]: "focus" } });
      const cells = distances.map((line) => line.map((distance) => (distance === null ? "" : String(distance))));
      scene.step(caption, [...shapes, ...table(cells, { x: 260, y: 10, rows: names, columns: names, states })], links);
    };
    show("At first, the table contains only the edges. Row a and column b: the way from a to b.", -1);
    for (let stopover = 0; stopover < places.length; stopover += 1) {
      show("Now " + stopover + " is allowed as a stopover.", stopover);
      for (let a = 0; a < places.length; a += 1) {
        for (let b = 0; b < places.length; b += 1) {
          const line = distances[a] as Array<number | null>;
          const [first, second, old] = [line[stopover], distances[stopover]?.[b], line[b]];
          if (typeof first !== "number" || typeof second !== "number" || (typeof old === "number" && old <= first + second)) {
            continue;
          }
          line[b] = first + second;
          show("From " + a + " to " + b + " through " + stopover + ": " + first + " + " + second + " = " + line[b] + (typeof old === "number" ? ", better than " + old + "." : ". There was no way before."), stopover, {
            [a + "-" + stopover]: "compare",
            [stopover + "-" + b]: "compare",
            [a + "-" + b]: "done",
          });
        }
      }
    }
    show("All nodes have been allowed. The table contains the lengths of all shortest ways.", -1);
    return scene.frames;
  },
};

export const shortestPathsAnimations: Record<string, Animation> = {
  relax,
  dijkstra,
  "bellman-ford": bellmanFord,
  "a-star": aStar,
  "all-distances": allDistances,
};
