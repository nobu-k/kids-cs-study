/** Messages between PythonRunner (page) and python_worker.ts (Web Worker). */
import type { Trace, TraceRequest } from "./steps/trace.js";

export interface RunMessage {
  type: "run";
  id: number;
  code: string;
  stdin: string;
}

/** Asks for the steps of a program (see steps/tracer.ts). */
export interface TraceMessage extends TraceRequest {
  type: "trace";
  id: number;
}

export type WorkerRequest = RunMessage | TraceMessage;

export interface OutputChunk {
  stream: "stdout" | "stderr" | "info";
  text: string;
}

export type WorkerResponse =
  | { type: "ready"; pyodideVersion: string; pythonVersion: string }
  | { type: "load-failed"; message: string }
  | { type: "output"; id: number; chunks: OutputChunk[] }
  | { type: "done"; id: number; exitCode: number; durationMs: number }
  /** The answer to a TraceMessage. The trace is null if the program is not valid. */
  | { type: "traced"; id: number; trace: Trace | null };
