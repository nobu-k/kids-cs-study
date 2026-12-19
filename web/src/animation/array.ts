/** Records animations of arrays: each step shows the elements in their slots. */
import { row, type Item, itemsOf, type RowOptions } from "./layout.js";
import { Recorder, type Link, type Shape, type State } from "./scene.js";

/** Gives the positions from `from` up to, but not including, `to` a state. */
export function range(from: number, to: number, state: State): Record<number, State> {
  return Object.fromEntries(Array.from({ length: Math.max(to - from, 0) }, (_, i) => [from + i, state]));
}

export class ArrayScene extends Recorder {
  /** The slots; `null` is an empty one. */
  items: Array<Item | null>;

  constructor(values: ReadonlyArray<number | string>, prefix = "item") {
    super();
    this.items = itemsOf(values, prefix);
  }

  /** Records the array with colored elements, and other shapes around it. */
  show(
    caption: string,
    states: Record<number, State | undefined> = {},
    extra: Shape[] = [],
    links: Link[] = [],
    options: RowOptions = {},
  ): void {
    this.step(caption, [...row(this.items, { ...options, states }), ...extra], links);
  }

  /** The number at a position. */
  at(index: number): number {
    return Number(this.items[index]?.text);
  }

  swap(i: number, j: number): void {
    const first = this.items[i] as Item | null;
    this.items[i] = this.items[j] as Item | null;
    this.items[j] = first;
  }

  get length(): number {
    return this.items.length;
  }
}
