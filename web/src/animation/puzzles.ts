/** Animations for the puzzles that are not graphs on a map. */
import { table } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const SOLVED = "123456780";

/** The boards after one move. The gap is 0. */
function nextBoards(board: string): string[] {
  const gap = board.indexOf("0");
  const [row, column] = [Math.floor(gap / 3), gap % 3];
  return [row > 0 ? -3 : 0, row < 2 ? 3 : 0, column > 0 ? -1 : 0, column < 2 ? 1 : 0]
    .filter((step) => step !== 0)
    .map((step) => {
      const tile = board[gap + step] as string;
      return [...board].map((cell) => (cell === "0" ? tile : cell === tile ? "0" : cell)).join("");
    });
}

function estimateOf(board: string): number {
  return [...board].reduce((sum, tile, position) => {
    const goal = Number(tile) - 1;
    return tile === "0" ? sum : sum + Math.abs(Math.floor(position / 3) - Math.floor(goal / 3)) + Math.abs((position % 3) - (goal % 3));
  }, 0);
}

/** A shortest list of boards from `start` to the solved one. */
function solvePuzzle(start: string): string[] {
  const previous = new Map<string, string | null>([[start, null]]);
  for (const board of previous.keys()) {
    if (board === SOLVED) {
      break;
    }
    for (const next of nextBoards(board)) {
      if (!previous.has(next)) {
        previous.set(next, board);
      }
    }
  }
  const boards: string[] = [];
  for (let board: string | null | undefined = SOLVED; typeof board === "string"; board = previous.get(board)) {
    boards.unshift(board);
  }
  return boards;
}

const slidingPuzzle: Animation = {
  title: "A shortest solution",
  frames() {
    const scene = new Recorder();
    const size = 52;
    const place = (position: number): { x: number; y: number } => ({ x: (position % 3) * size, y: Math.floor(position / 3) * size });
    const show = (caption: string, board: string, moved = ""): void => {
      scene.step(caption, [
        ...Array.from({ length: 9 }, (_, position): Shape => ({ id: "place" + position, kind: "slot", ...place(position), text: "", width: size - 4, height: size - 4 })),
        ...[...board].flatMap((tile, position): Shape[] =>
          tile === "0"
            ? []
            : [{ id: "tile" + tile, kind: "box", ...place(position), text: tile, width: size - 8, height: size - 8, state: tile === moved ? "focus" : SOLVED[position] === tile ? "done" : undefined }],
        ),
      ]);
    };
    const boards = solvePuzzle("152706483");
    const first = boards[0] as string;
    show("Green tiles are in the right place. The estimate, the sum of the distances of all tiles, is " + estimateOf(first) + ". The solution needs " + (boards.length - 1) + " moves.", first);
    boards.slice(1).forEach((board, index) => {
      const before = boards[index] as string;
      const tile = before[board.indexOf("0")] as string;
      show("Move " + (index + 1) + ": slide the " + tile + " into the gap. The estimate is " + estimateOf(board) + ".", board, tile);
    });
    show("Solved!", SOLVED);
    return scene.frames;
  },
};

const hanoi: Animation = {
  title: "The towers of Hanoi",
  numbers: { label: "Number of disks (1 to 5)", initial: [3], count: [1, 1] },
  frames([wanted = 3]) {
    const count = Math.min(Math.max(wanted, 1), 5);
    const scene = new Recorder();
    const pegs: number[][] = [Array.from({ length: count }, (_, index) => count - index), [], []];
    const distance = 60 + count * 26;
    const show = (caption: string, moved?: number): void => {
      scene.step(caption, [
        ...pegs.flatMap((_, peg): Shape[] => [
          { id: "peg" + peg, kind: "box", x: peg * distance, y: (-count * 26) / 2 + 4, text: "", width: 6, height: count * 26 + 18, state: "wall" },
          { id: "name" + peg, kind: "text", x: peg * distance, y: 34, text: "peg " + peg },
        ]),
        ...pegs.flatMap((disks, peg) =>
          disks.map((disk, height): Shape => ({
            id: "disk" + disk,
            kind: "box",
            x: peg * distance,
            y: -height * 26,
            text: String(disk),
            width: 24 + disk * 26,
            height: 22,
            state: disk === moved ? "focus" : undefined,
          })),
        ),
      ]);
    };
    const total = 2 ** count - 1;
    show("Move " + (count === 1 ? "the disk" : "all " + count + " disks") + " from peg 0 to peg 2. This takes " + total + (total === 1 ? " move." : " moves."));
    let moves = 0;
    const move = (disks: number, source: number, target: number, spare: number): void => {
      if (disks === 0) {
        return;
      }
      move(disks - 1, source, spare, target);
      pegs[target]?.push(pegs[source]?.pop() as number);
      moves += 1;
      const reason = disks === 1 ? "" : disks === count ? " All smaller disks are on peg " + spare + ", so the largest one can move now." : " The smaller ones are out of the way.";
      show("Move " + moves + ": disk " + disks + " from peg " + source + " to peg " + target + "." + reason, disks);
      move(disks - 1, spare, target, source);
    };
    move(count, 0, 2, 1);
    show("The whole tower is on peg 2.");
    return scene.frames;
  },
};

const backtracking: Animation = {
  title: "Backtracking in a small Sudoku",
  frames() {
    const scene = new Recorder();
    const given = ["1...", "..3.", ".4..", "...2"];
    const grid = given.map((line) => [...line].map((sign) => (sign === "." ? 0 : Number(sign))));
    const show = (caption: string, row = -1, column = -1, state: State = "focus"): void => {
      const states: Record<string, State> = {};
      given.forEach((line, r) =>
        [...line].forEach((sign, c) => {
          states[r + "-" + c] = sign !== "." ? "wall" : "muted";
          if (sign === "." && grid[r]?.[c] !== 0) {
            states[r + "-" + c] = "compare";
          }
        }),
      );
      if (row >= 0) {
        states[row + "-" + column] = state;
      }
      const cells = grid.map((line) => line.map((digit) => (digit === 0 ? "" : String(digit))));
      // A gap between the boxes.
      scene.step(caption, table(cells, { states, cellSize: 44 }).map((shape) => ({ ...shape, x: shape.x + (shape.x > 60 ? 6 : 0), y: shape.y + (shape.y > 60 ? 6 : 0) })));
    };
    show("A Sudoku with the digits 1 to 4. Each row, each column and each of the four boxes needs all of them.");
    const candidates = (row: number, column: number): number[] => {
      const [top, left] = [row - (row % 2), column - (column % 2)];
      const taken = [0, 1, 2, 3].flatMap((i) => [grid[row]?.[i], grid[i]?.[column], grid[top + (i >> 1)]?.[left + (i % 2)]]);
      return [1, 2, 3, 4].filter((digit) => !taken.includes(digit));
    };
    const solve = (): boolean => {
      const row = grid.findIndex((line) => line.includes(0));
      if (row < 0) {
        return true;
      }
      const line = grid[row] as number[];
      const column = line.indexOf(0);
      const possible = candidates(row, column);
      if (possible.length === 0) {
        show("No digit fits into this cell. One of the digits before must be wrong. Go back.", row, column, "wrong");
        return false;
      }
      for (const digit of possible) {
        line[column] = digit;
        const choice = possible.length === 1 ? "The only candidate for this cell is " + digit : "The candidates for this cell are " + possible.join(" and ");
        show(choice + ". Try " + digit + ", and solve the rest.", row, column);
        if (solve()) {
          return true;
        }
        line[column] = 0;
        show("It did not work with " + digit + ". Make the cell empty again." + (digit === possible[possible.length - 1] ? " There is no other candidate, so go back further." : ""), row, column, "wrong");
      }
      return false;
    };
    solve();
    show("No cell is empty. The puzzle is solved.");
    return scene.frames;
  },
};

const LINES = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]] as const;

interface Game {
  /** Two games can lead to the same board, so the board is not enough to tell them apart. */
  id: string;
  board: string;
  x: number;
  y: number;
  children: Game[];
  value: number | null;
}

const minimax: Animation = {
  title: "Looking at all games until the end",
  frames() {
    const scene = new Recorder();
    const winner = (board: string): string | null => {
      const line = LINES.find(([a, b, c]) => board[a] !== "." && board[a] === board[b] && board[b] === board[c]);
      return line === undefined ? null : (board[line[0]] as string);
    };
    const isOver = (board: string): boolean => winner(board) !== null || !board.includes(".");
    const playerOf = (board: string): string => ([...board].filter((cell) => cell !== ".").length % 2 === 0 ? "X" : "O");
    let column = 0;
    const create = (board: string, id: string, depth: number): Game => {
      const children = isOver(board)
        ? []
        : [...board].flatMap((cell, index) => (cell === "." ? [create(board.slice(0, index) + playerOf(board) + board.slice(index + 1), id + "-" + index, depth + 1)] : []));
      let x = column * 84;
      if (children.length === 0) {
        column += 1;
      } else {
        x = ((children[0] as Game).x + (children[children.length - 1] as Game).x) / 2;
      }
      return { id, board, x, y: depth * 108, children, value: null };
    };
    const root = create("XOXO.X.O.", "game", 0);
    const visible = new Set<Game>([root]);
    const show = (caption: string, focused?: Game, chosen?: Game): void => {
      const shapes: Shape[] = [];
      const links: Link[] = [];
      for (const game of visible) {
        const { id } = game;
        shapes.push({
          id,
          kind: "box",
          x: game.x,
          y: game.y,
          text: "",
          width: 60,
          height: 60,
          state: game === focused ? "compare" : game === chosen ? "done" : undefined,
          note: game.value === null ? undefined : "result " + game.value,
        });
        [...game.board].forEach((cell, index) =>
          shapes.push({ id: id + "/" + index, kind: "text", x: game.x + ((index % 3) - 1) * 18, y: game.y + (Math.floor(index / 3) - 1) * 18, text: cell === "." ? "·" : cell }),
        );
        links.push(...game.children.filter((child) => visible.has(child)).map((child) => ({ id: "to-" + child.id, from: id, to: child.id })));
      }
      scene.step(caption, shapes, links);
    };
    show("It is X's turn. How will this game end if nobody makes a mistake?", root);
    const visit = (game: Game): number => {
      const { board } = game;
      if (isOver(board)) {
        const won = winner(board);
        game.value = won === "X" ? 1 : won === "O" ? -1 : 0;
        show("The game is over: " + (won === null ? "it is a draw. The result is 0." : won + " has won. The result is " + game.value + "."), game);
        return game.value;
      }
      const player = playerOf(board);
      game.children.forEach((child) => visible.add(child));
      show(player + " has " + (game.children.length === 1 ? "only one move." : game.children.length + " possible moves. Look at each of them."), game);
      const values = game.children.map(visit);
      game.value = player === "X" ? Math.max(...values) : Math.min(...values);
      const chosen = game.children[values.indexOf(game.value)] as Game;
      show(
        values.length === 1
          ? "There was only one move, so the result is " + game.value + ", too."
          : player + " takes the " + (player === "X" ? "greatest" : "smallest") + " of the results " + values.join(", ") + ". This is " + game.value + ".",
        game,
        chosen,
      );
      return game.value;
    };
    visit(root);
    return scene.frames;
  },
};

export const puzzleAnimations: Record<string, Animation> = {
  "sliding-puzzle": slidingPuzzle,
  hanoi,
  backtracking,
  minimax,
};
