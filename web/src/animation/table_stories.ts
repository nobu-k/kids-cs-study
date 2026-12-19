/**
 * Animations of tables, e.g. what a query does with them. A table is written as
 *
 *   "book: title pages; f Emma 474; . Kokoro 248"
 *
 * with its name, its columns and its rows. Each row begins with a mark: "." for none, or a
 * letter as in story.ts. "~" stands for a space. A row that is at another place of the same
 * table in the next frame moves there.
 */
import { label } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const STATES: Readonly<Record<string, State>> = { f: "focus", c: "compare", d: "done", m: "muted", w: "wrong" };
const HEIGHT = 28;
const GAP = 44;

interface Table {
  name: string;
  columns: string[];
  rows: Array<{ mark: string; cells: string[] }>;
}

export type TableFrame = readonly [caption: string, ...tables: string[]];

const wordsOf = (text: string): string[] => text.split(" ").filter((word) => word !== "");
const spaces = (text: string): string => text.replaceAll("~", " ");

function parse(text: string): Table {
  const colon = text.indexOf(":");
  const [columns = "", ...rows] = text.slice(colon + 1).split(";");
  return {
    name: text.slice(0, colon),
    columns: wordsOf(columns).map(spaces),
    rows: rows
      .filter((row) => row.trim() !== "")
      .map((row) => {
        const [mark = ".", ...cells] = wordsOf(row);
        return { mark, cells: cells.map(spaces) };
      }),
  };
}

/** Shows tables side by side. A line that begins with "= " is a text below them. */
export function tableStory(title: string, ...frames: readonly TableFrame[]): Animation {
  return {
    title,
    frames() {
      const scene = new Recorder();
      const parsed = frames.map(([caption, ...tables]) => ({
        caption,
        texts: tables.filter((table) => table.startsWith("= ")).map((text) => text.slice(2)),
        tables: tables.filter((table) => !table.startsWith("= ")).map(parse),
      }));
      const all = parsed.flatMap(({ tables }) => tables);
      const names = [...new Set(all.map(({ name }) => name))];
      /** The widths of the columns, so that all rows of all frames fit. */
      const widths = names.map((name) => {
        const same = all.filter((table) => table.name === name);
        const count = Math.max(...same.map((table) => table.columns.length));
        return Array.from({ length: count }, (_, column) =>
          Math.max(34, ...same.flatMap((table) => [table.columns, ...table.rows.map((row) => row.cells)]).map((cells) => (cells[column] ?? "").length * 8.4 + 14)),
        );
      });
      const lines = Math.max(...all.map((table) => table.rows.length));
      for (const { caption, tables, texts } of parsed) {
        const shapes: Shape[] = [];
        let left = 0;
        names.forEach((name, index) => {
          const columns = widths[index] as number[];
          const total = columns.reduce((sum, width) => sum + width, 0);
          const table = tables.find((other) => other.name === name);
          if (table !== undefined) {
            const seen = new Map<string, number>();
            const add = (id: string, cells: string[], y: number, header: boolean, state?: State): void => {
              let x = left;
              columns.forEach((width, column) => {
                const text = cells[column];
                if (text !== undefined) {
                  const place = { x: x + width / 2, y, text };
                  shapes.push(header ? { id: id + column, kind: "text", ...place } : { id: id + column, kind: "box", ...place, width: width - 2, height: HEIGHT - 2, state });
                }
                x += width;
              });
            };
            const title = label(name + "/name", spaces(name), left, -HEIGHT - 4);
            shapes.push({ ...title, x: left + (name.length * 8.4) / 2, state: "muted" });
            add(name + "/head/", table.columns, 0, true);
            table.rows.forEach(({ mark, cells }, line) => {
              const key = cells.join("/");
              const count = seen.get(key) ?? 0;
              seen.set(key, count + 1);
              add(name + "/" + key + "#" + count + "/", cells, (line + 1) * HEIGHT, false, STATES[mark]);
            });
          }
          left += total + GAP;
        });
        texts.forEach((text, index) => {
          const shape = label("text" + index, text, 0, (lines + 1) * HEIGHT + 12 + index * 24);
          shapes.push({ ...shape, x: (text.length * 8.4) / 2 });
        });
        scene.step(caption, shapes);
      }
      return scene.frames;
    },
  };
}

const rowsText = (rows: ReadonlyArray<readonly [mark: string, text: string]>): string => rows.map(([mark, text]) => "; " + mark + " " + text).join("");

/** Goes through the rows of a table, and copies those that `keep` accepts into the result. */
export function scanStory(
  title: string,
  table: string,
  rows: readonly string[],
  result: string,
  /** Returns the row of the result, or null if there is none, and what is said about it. */
  look: (cells: string[]) => readonly [row: string | null, text: string],
  end: string,
): Animation {
  const frames: TableFrame[] = [["The query looks at the rows one by one.", table + rowsText(rows.map((row) => [".", row])), result]];
  const found: string[] = [];
  rows.forEach((row, index) => {
    const [copy, text] = look(wordsOf(row).map(spaces));
    if (copy !== null) {
      found.push(copy);
    }
    const marks = rows.map((other, position): [string, string] => [position < index ? "m" : position === index ? (copy === null ? "w" : "f") : ".", other]);
    frames.push([text, table + rowsText(marks), result + rowsText(found.map((other, position) => [copy !== null && position === found.length - 1 ? "f" : ".", other]))]);
  });
  frames.push([end, table + rowsText(rows.map((row) => [".", row])), result + rowsText(found.map((row) => ["d", row]))]);
  return tableStory(title, ...frames);
}

/** Puts together the rows of two tables that fit. With `outer`, rows on the left without a partner stay. */
export function joinStory(
  title: string,
  left: string,
  leftRows: readonly string[],
  right: string,
  rightRows: readonly string[],
  fits: (left: string[], right: string[]) => boolean,
  result: string,
  combine: (left: string[], right: string[] | null) => string,
  texts: { pair(left: string[], count: number): string; end: string; outer?: boolean },
): Animation {
  const cellsOf = (row: string): string[] => wordsOf(row);
  const frames: TableFrame[] = [["Two tables. Which rows belong together?", left + rowsText(leftRows.map((row) => [".", row])), right + rowsText(rightRows.map((row) => [".", row])), result]];
  const found: string[] = [];
  leftRows.forEach((row, index) => {
    const partners = rightRows.filter((other) => fits(cellsOf(row), cellsOf(other)));
    const before = found.length;
    found.push(...partners.map((other) => combine(cellsOf(row), cellsOf(other))));
    if (partners.length === 0 && texts.outer === true) {
      found.push(combine(cellsOf(row), null));
    }
    frames.push([
      texts.pair(cellsOf(row).map(spaces), partners.length),
      left + rowsText(leftRows.map((other, position) => [position === index ? "f" : position < index ? "m" : ".", other])),
      right + rowsText(rightRows.map((other) => [partners.includes(other) ? "f" : ".", other])),
      result + rowsText(found.map((other, position) => [position >= before ? "f" : ".", other])),
    ]);
  });
  frames.push([texts.end, left + rowsText(leftRows.map((row) => [".", row])), right + rowsText(rightRows.map((row) => [".", row])), result + rowsText(found.map((row) => ["d", row]))]);
  return tableStory(title, ...frames);
}
