/**
 * The steps of an animation, as data. An animation is a list of frames, and each
 * frame describes completely what is visible. The player (player.ts) moves the
 * shapes from their place in one frame to their place in the next one.
 */

/** What is special about a shape or a link. The player shows it with a color. */
export type State = "focus" | "compare" | "done" | "muted" | "wrong" | "wall";

/** Something at a place. The coordinates are those of its center. */
export interface Shape {
  /** A shape with the same id in the next frame is the same thing: it moves. */
  id: string;
  /** "slot" is an empty place, and "text" has no border. */
  kind: "box" | "circle" | "slot" | "text";
  x: number;
  y: number;
  text: string;
  width?: number;
  height?: number;
  state?: State | undefined;
  /** A small text below the shape, or above it. */
  note?: string | undefined;
  noteAbove?: boolean;
  /** Whether the small text is on the right instead. */
  noteBeside?: boolean;
  /** Names of variables that refer to the shape, above it. */
  tag?: string | undefined;
}

/** A line between two shapes. */
export interface Link {
  id: string;
  from: string;
  to: string;
  arrow?: boolean;
  text?: string | undefined;
  state?: State | undefined;
  /** How far the line is beside the centers, so that two opposite links do not cover each other. */
  shift?: number;
}

export interface Frame {
  caption: string;
  shapes: Shape[];
  links: Link[];
}

/** Numbers that students can exchange for their own. */
export interface NumberInput {
  label: string;
  initial: number[];
  /** The smallest and the greatest number of numbers. */
  count: readonly [min: number, max: number];
}

export interface Animation {
  title: string;
  numbers?: NumberInput;
  /** Creates the frames. `numbers` is empty if the animation has no `numbers`. */
  frames(numbers: number[]): Frame[];
}

export const BOX_SIZE = 40;
export const CIRCLE_SIZE = 36;
/** The height of the small text below or above a shape. */
export const NOTE_HEIGHT = 16;

export function widthOf(shape: Shape): number {
  // A text has no border, but links must not touch its letters.
  const textWidth = shape.kind === "text" ? shape.text.length * 8.4 + 8 : 0;
  return shape.width ?? Math.max(shape.kind === "circle" ? CIRCLE_SIZE : BOX_SIZE, textWidth);
}

export function heightOf(shape: Shape): number {
  return shape.height ?? (shape.kind === "circle" ? CIRCLE_SIZE : shape.kind === "text" ? 20 : BOX_SIZE);
}

/** Collects the frames of an animation. */
export class Recorder {
  readonly frames: Frame[] = [];

  step(caption: string, shapes: Shape[], links: Link[] = []): void {
    this.frames.push({ caption, shapes, links });
  }
}

/** The part of the plane that the shapes of all frames need. */
export function bounds(frames: Frame[]): { x: number; y: number; width: number; height: number } {
  let [left, top, right, bottom] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const shape of frames.flatMap((frame) => frame.shapes)) {
    // About 7 units for each character of a text.
    const textWidth = Math.max(
      shape.kind === "text" ? shape.text.length * 7.5 : 0,
      (shape.note ?? "").length * 6.5,
      (shape.tag ?? "").length * 7.5,
    );
    const halfWidth = Math.max(widthOf(shape), textWidth) / 2;
    const halfHeight = heightOf(shape) / 2;
    left = Math.min(left, shape.x - halfWidth);
    right = Math.max(right, shape.x + (shape.noteBeside ? widthOf(shape) / 2 + textWidth : halfWidth));
    const noteHeight = shape.note === undefined || shape.noteBeside ? 0 : NOTE_HEIGHT;
    const tagHeight = shape.tag === undefined ? 0 : NOTE_HEIGHT;
    top = Math.min(top, shape.y - halfHeight - Math.max(shape.noteAbove ? noteHeight : 0, tagHeight));
    bottom = Math.max(bottom, shape.y + halfHeight + (shape.noteAbove ? 0 : noteHeight));
  }
  const margin = 10;
  return {
    x: left - margin,
    y: top - margin,
    width: right - left + 2 * margin,
    height: bottom - top + 2 * margin,
  };
}

/** Parses what a student has typed. Returns a message if it cannot be used. */
export function parseNumbers(text: string, input: NumberInput): number[] | string {
  const words = text.split(/[\s,;]+/).filter((word) => word !== "");
  const numbers = words.map(Number);
  if (numbers.some((number) => !Number.isInteger(number) || number < -99 || number > 999)) {
    return "Use whole numbers from -99 to 999.";
  }
  const [min, max] = input.count;
  if (numbers.length < min || numbers.length > max) {
    return "Use " + min + " to " + max + " numbers.";
  }
  return numbers;
}

/** Other numbers for `input`, as many as there are initially. */
export function randomNumbers(input: NumberInput): number[] {
  const numbers = new Set<number>();
  while (numbers.size < input.initial.length) {
    numbers.add(1 + Math.floor(Math.random() * 99));
  }
  return [...numbers];
}
