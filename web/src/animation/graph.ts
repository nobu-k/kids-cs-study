/** Animations for the topic "Graph". */
import { graph, table, type GraphEdge } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const PLACES: ReadonlyArray<readonly [number, number]> = [
  [0, 0],
  [100, 0],
  [0, 100],
  [100, 100],
  [200, 50],
];
const EDGES: ReadonlyArray<GraphEdge> = [
  { from: 0, to: 1 },
  { from: 0, to: 2 },
  { from: 1, to: 3 },
  { from: 1, to: 4 },
  { from: 2, to: 3 },
  { from: 4, to: 3 },
];
const RIGHT = 310;

/** The lists of neighbors, to the right of the graph. */
function lists(edges: ReadonlyArray<GraphEdge>, states: Record<string, State> = {}): Shape[] {
  return PLACES.flatMap((_, node): Shape[] => [
    { id: "list" + node, kind: "text", x: RIGHT, y: node * 32 - 14, text: node + ":" },
    ...edges
      .filter(({ from }) => from === node)
      .map(({ from, to }, index): Shape => ({
        id: "entry" + from + "-" + to,
        kind: "box",
        x: RIGHT + 36 + index * 34,
        y: node * 32 - 14,
        text: String(to),
        width: 30,
        height: 28,
        state: states[from + "-" + to],
      })),
  ]);
}

const addEdge: Animation = {
  title: "A graph and its lists of neighbors",
  frames() {
    const scene = new Recorder();
    const show = (caption: string, count: number, focused?: GraphEdge): void => {
      const edges = EDGES.slice(0, count);
      const states: Record<string, State> = focused === undefined ? {} : { [focused.from + "-" + focused.to]: "focus" };
      const { shapes, links } = graph(PLACES, edges, { directed: true, linkStates: states, states: focused === undefined ? {} : { [focused.from]: "compare" } });
      scene.step(caption, [...shapes, ...lists(edges, states)], links);
    };
    show("Five nodes without edges. Each node has an empty list.", 0);
    EDGES.forEach((edge, index) => {
      show("add_edge(" + edge.from + ", " + edge.to + "): " + edge.to + " goes to the end of the list of " + edge.from + ".", index + 1, edge);
    });
    show("The lists contain the same information as the picture.", EDGES.length);
    return scene.frames;
  },
};

const inDegrees: Animation = {
  title: "Counting the edges that arrive",
  frames() {
    const scene = new Recorder();
    const counts = PLACES.map(() => 0);
    const show = (caption: string, focused?: GraphEdge): void => {
      const states: Record<string, State> = focused === undefined ? {} : { [focused.from + "-" + focused.to]: "focus" };
      const { shapes, links } = graph(PLACES, EDGES, {
        directed: true,
        linkStates: states,
        states: focused === undefined ? {} : { [focused.to]: "focus" },
        notes: counts.map((count) => "in: " + count),
      });
      scene.step(caption, [...shapes, ...lists(EDGES, states)], links);
    };
    show("Begin with 0 for each node.");
    for (const edge of EDGES) {
      counts[edge.to] = (counts[edge.to] as number) + 1;
      show(edge.to + " is in the list of " + edge.from + ". So one more edge arrives at " + edge.to + ".", edge);
    }
    show("Each edge was visited once, and all nodes have their result.");
    return scene.frames;
  },
};

const matrix: Animation = {
  title: "From lists to a matrix",
  frames() {
    const scene = new Recorder();
    const cells = PLACES.map(() => PLACES.map(() => ""));
    const names = PLACES.map((_, node) => String(node));
    const show = (caption: string, focused?: GraphEdge): void => {
      const key = focused === undefined ? "" : focused.from + "-" + focused.to;
      const { shapes, links } = graph(PLACES, EDGES, { directed: true, linkStates: { [key]: "focus" } });
      scene.step(caption, [...shapes, ...table(cells, { x: RIGHT, y: 0, rows: names, columns: names, cellSize: 30, states: { [key]: "focus" } })], links);
    };
    show("The table has a row for each start and a column for each target. At first, everything is False.");
    for (const edge of EDGES) {
      (cells[edge.from] as string[])[edge.to] = "✓";
      show("The edge from " + edge.from + " to " + edge.to + " belongs to row " + edge.from + " and column " + edge.to + ".", edge);
    }
    show("Most entries are empty. This is why lists need less memory for most graphs.");
    return scene.frames;
  },
};

export const graphAnimations: Record<string, Animation> = {
  "graph-add-edge": addEdge,
  "graph-in-degrees": inDegrees,
  "graph-matrix": matrix,
};
