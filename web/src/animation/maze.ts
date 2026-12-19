/** Animations for the topics "Maze" and "Word ladder". */
import { graph, table, type GraphEdge } from "./layout.js";
import { Recorder, type Animation, type State } from "./scene.js";

const MAZE = ["#########", "#S..#...#", "#.#.#.#.#", "#.#...#.#", "#.###.#.#", "#.....#G#", "#########"];

function keyOf(sign: string): string {
  const row = MAZE.findIndex((line) => line.includes(sign));
  return row + "-" + (MAZE[row] as string).indexOf(sign);
}

/** The cells in waves: each one is one step further away from the start. */
function wavesFrom(start: string): { waves: string[][]; previous: Record<string, string | null> } {
  const previous: Record<string, string | null> = { [start]: null };
  const waves = [[start]];
  for (;;) {
    const next: string[] = [];
    for (const cell of waves[waves.length - 1] as string[]) {
      const [r, c] = cell.split("-").map(Number) as [number, number];
      for (const [a, b] of [[r - 1, c], [r + 1, c], [r, c - 1], [r, c + 1]] as const) {
        const key = a + "-" + b;
        if (MAZE[a]?.[b] !== "#" && !(key in previous)) {
          previous[key] = cell;
          next.push(key);
        }
      }
    }
    if (next.length === 0) {
      return { waves, previous };
    }
    waves.push(next);
  }
}

/** Draws the maze with a number in each cell that has been found. */
function drawMaze(scene: Recorder, caption: string, texts: Record<string, string>, states: Record<string, State>): void {
  const all: Record<string, State> = {};
  const cells = MAZE.map((line, r) =>
    [...line].map((sign, c) => {
      const key = r + "-" + c;
      all[key] = sign === "#" ? "wall" : (states[key] ?? "muted");
      return sign === "#" ? "" : sign === "." ? (texts[key] ?? "") : sign;
    }),
  );
  scene.step(caption, table(cells, { states: all }));
}

const explore: Animation = {
  title: "The search spreads through the maze",
  frames() {
    const scene = new Recorder();
    const { waves } = wavesFrom(keyOf("S"));
    const texts: Record<string, string> = {};
    const states: Record<string, State> = {};
    drawMaze(scene, "The search begins at S. It will write the number of steps into each cell.", texts, { [keyOf("S")]: "focus" });
    const goal = keyOf("G");
    for (const [distance, wave] of waves.entries()) {
      if (distance === 0) {
        states[keyOf("S")] = "compare";
        continue;
      }
      for (const cell of wave) {
        texts[cell] = String(distance);
        states[cell] = "focus";
      }
      const found = wave.includes(goal) ? " G has been found: the shortest way has " + distance + " steps." : "";
      drawMaze(scene, (wave.length === 1 ? "One cell is " : wave.length + " cells are ") + distance + (distance === 1 ? " step" : " steps") + " away." + found, texts, states);
      for (const cell of wave) {
        states[cell] = "compare";
      }
    }
    return scene.frames;
  },
};

const walkBack: Animation = {
  title: "From the goal back to the start",
  frames() {
    const scene = new Recorder();
    const { previous } = wavesFrom(keyOf("S"));
    const arrows: Record<string, string> = { "-1-0": "↑", "1-0": "↓", "0--1": "←", "0-1": "→" };
    const texts: Record<string, string> = {};
    for (const [cell, before] of Object.entries(previous)) {
      if (before !== null) {
        const [r, c] = cell.split("-").map(Number) as [number, number];
        const [a, b] = before.split("-").map(Number) as [number, number];
        texts[cell] = arrows[a - r + "-" + (b - c)] as string;
      }
    }
    const states: Record<string, State> = {};
    drawMaze(scene, "Each arrow points to the cell from which this one was found. At S, you cannot see which way leads to the goal.", texts, states);
    let cell: string | null = keyOf("G");
    let count = 0;
    while (cell !== null) {
      states[cell] = "focus";
      drawMaze(
        scene,
        count === 0 ? "Begin at the goal." : previous[cell] === null ? "S was not found from another cell. The way is complete, and it has " + count + " steps." : "Follow the arrow to the cell before.",
        texts,
        states,
      );
      states[cell] = "done";
      cell = previous[cell] ?? null;
      count += 1;
    }
    drawMaze(scene, "This is the shortest way, collected from its end. Turn it around.", texts, states);
    return scene.frames;
  },
};

const WORDS: ReadonlyArray<readonly [word: string, x: number, y: number]> = [
  ["cold", 0, 60],
  ["cord", 110, 60],
  ["card", 220, 0],
  ["word", 220, 120],
  ["ward", 330, 0],
  ["worm", 330, 120],
  ["warm", 440, 60],
  ["bold", 0, 140],
];

function differences(a: string, b: string): number {
  return [...a].filter((letter, index) => letter !== b[index]).length;
}

const wordLadder: Animation = {
  title: "From cold to warm",
  frames() {
    const scene = new Recorder();
    const names = WORDS.map(([word]) => word);
    const edges: GraphEdge[] = names.flatMap((a, from) => names.flatMap((b, to) => (from < to && differences(a, b) === 1 ? [{ from, to }] : [])));
    const neighbors = (node: number): number[] => edges.flatMap(({ from, to }) => (from === node ? [to] : to === node ? [from] : []));
    const steps: Record<number, number> = {};
    const states: Record<number, State | undefined> = {};
    const linkStates: Record<string, State | undefined> = {};
    const show = (caption: string): void => {
      const drawn = graph(
        WORDS.map(([, x, y]) => [x, y] as const),
        edges,
        { names, states, linkStates, notes: names.map((_, node) => (node in steps ? "steps: " + steps[node] : undefined)) },
      );
      scene.step(caption, drawn.shapes.map((shape) => ({ ...shape, kind: "box" as const, width: 58, height: 32 })), drawn.links);
    };
    show("Each word is a node. An edge connects two words that differ in exactly one letter.");
    const goal = names.indexOf("warm");
    steps[goal] = 0;
    states[goal] = "focus";
    show("Begin the search at the goal, warm.");
    let wave = [goal];
    while (wave.length > 0) {
      const next = [...new Set(wave.flatMap(neighbors))].filter((node) => !(node in steps));
      wave.forEach((node) => {
        states[node] = "compare";
      });
      next.forEach((node) => {
        steps[node] = (steps[wave[0] as number] as number) + 1;
        states[node] = "focus";
      });
      if (next.length > 0) {
        show(next.map((node) => names[node]).join(" and ") + (next.length > 1 ? " are " : " is ") + steps[next[0] as number] + (steps[next[0] as number] === 1 ? " step" : " steps") + " away from warm.");
      }
      wave = next;
    }
    let word = names.indexOf("cold");
    states[word] = "done";
    show("Now begin at cold, and always go to a word with a smaller number.");
    while (word !== goal) {
      const next = neighbors(word).find((node) => (steps[node] as number) < (steps[word] as number)) as number;
      linkStates[Math.min(word, next) + "-" + Math.max(word, next)] = "done";
      states[next] = "done";
      show("From " + names[word] + " to " + names[next] + ": " + steps[next] + " to go.");
      word = next;
    }
    return scene.frames;
  },
};

export const mazeAnimations: Record<string, Animation> = {
  "maze-explore": explore,
  "maze-walk-back": walkBack,
  "word-ladder": wordLadder,
};
