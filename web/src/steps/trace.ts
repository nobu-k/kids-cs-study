/** What tracer.ts records. */

/** Which steps to record. */
export interface TraceRequest {
  code: string;
  /** The name of the test function to run, or null for the whole program. */
  test: string | null;
  /** The lines with the student's functions. */
  firstLine: number;
  lastLine: number;
}

/** A text, or the number of an object in the heap of the same step. */
export type Value = string | number;

export interface HeapObject {
  /** The name of the Python class. */
  type: string;
  /** The object as a short text. If the kind is "text", the name of the variable. */
  text: string;
  /** "text" is a string or a tuple that the function reads by position. */
  kind: "list" | "set" | "dict" | "object" | "text";
  /** The number of all elements. Only the first of them are in `items` or `entries`. */
  length?: number;
  /** The elements of a list or a set, or the letters of a text. */
  items?: Value[];
  /** The keys and values of a dictionary. */
  entries?: [key: string, value: Value][];
  /** The fields of an object. */
  fields?: [name: string, value: Value][];
}

export interface Step {
  /** "line": the line comes next. "return" and "raise": the function ends. */
  event: "line" | "return" | "raise";
  line: number;
  /** The calls of the student's functions, such as "sort(0, 5)". The last one is the current one. */
  stack: string[];
  /** The variables of the current function. */
  variables: [name: string, value: Value][];
  /** Positions in lists at which the function's expressions look, e.g. `i` in `a[i]`. */
  indices: [list: number, index: number, text: string][];
  heap: Record<string, HeapObject>;
  /** What the function returns. */
  result?: Value;
  /** The error that the function raises. */
  message?: string;
  /** The line of the test that has called the student's functions. */
  caller?: [line: number, text: string];
}

export interface Trace {
  steps: Step[];
  /** "stopped" means that the program has not ended after many steps. */
  end: "passed" | "failed" | "stopped";
  /** Why the test failed. */
  message: string;
}
