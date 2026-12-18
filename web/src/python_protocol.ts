/** Messages between PythonRunner (page) and python_worker.ts (Web Worker). */

export interface RunMessage {
  type: "run";
  id: number;
  code: string;
  stdin: string;
}

export type WorkerRequest = RunMessage;

export interface OutputChunk {
  stream: "stdout" | "stderr" | "info";
  text: string;
}

export type WorkerResponse =
  | { type: "ready"; pyodideVersion: string; pythonVersion: string }
  | { type: "load-failed"; message: string }
  | { type: "output"; id: number; chunks: OutputChunk[] }
  | { type: "done"; id: number; exitCode: number; durationMs: number };
