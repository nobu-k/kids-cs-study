/**
 * Shows the tables that a program prints, e.g. the result of a query. Each of them is a
 * line of the output, whose parts are separated by tabs:
 *
 *   @table <caption> <JSON, see Table>
 */
import { create } from "./dom.js";

interface Table {
  columns: string[];
  rows: string[][];
  /** For each row "", "wrong" or "missing". */
  marks?: string[];
  /** The number of rows, if not all of them are here. */
  all?: number;
}

/** Returns the table, or null if `json` does not describe one. */
export function resultTable(caption: string, json: string): HTMLElement | null {
  let table: Table;
  try {
    table = JSON.parse(json) as Table;
  } catch {
    return null;
  }
  const element = create("table", "result");
  element.append(create("caption", "", caption));
  const addRow = (cells: string[], kind: "th" | "td", mark: string): void => {
    const row = create("tr", mark);
    row.append(
      ...cells.map((cell) => {
        const isNumber = kind === "td" && /^-?\d+(\.\d+)?$/.test(cell);
        return create(kind, cell === "NULL" && kind === "td" ? "null" : isNumber ? "number" : "", cell);
      }),
    );
    element.append(row);
  };
  addRow(table.columns, "th", "");
  table.rows.forEach((row, index) => addRow(row, "td", table.marks?.[index] ?? ""));
  const hidden = (table.all ?? 0) - table.rows.length;
  const note = hidden > 0 ? "and " + hidden + " more" : table.rows.length === 0 ? "no rows" : "";
  if (note !== "") {
    const cell = create("td", "note", note);
    cell.colSpan = table.columns.length;
    const row = create("tr");
    row.append(cell);
    element.append(row);
  }
  return element;
}
