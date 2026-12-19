/**
 * The common interface of language runners. The UI only talks to runners, so
 * it does not care whether code runs in the browser (Python, via Pyodide) or on
 * the local server (Rust).
 */

import type { Trace, TraceRequest } from "./steps/trace.js";

/** Where a language's code is executed. */
export type Location = "browser" | "local-server";

export interface LanguageInfo {
  /** Language id used in lessons.json, e.g. "python". */
  readonly id: string;
  /** Display name, e.g. "Python". */
  readonly name: string;
  readonly location: Location;
  /** Runtime version, once known (e.g. "rustc 1.99.1 ..."). */
  version?: string;
}

export interface RunRequest {
  code: string;
  stdin: string;
}

/** "info" is for messages from the environment itself (not the program). */
export type OutputStream = "stdout" | "stderr" | "info";

/** Receives output while a program runs. */
export interface OutputSink {
  write(stream: OutputStream, text: string): void;
  /** Says what the user waits for. The text disappears when there is output, or at the end. */
  wait(text: string): void;
}

export interface RunResult {
  /** Whether the program compiled and exited with code 0. */
  ok: boolean;
  /** How the run ended, e.g. "exit code 0" or "compile error". */
  summary: string;
  /** The exit code, if the program exited normally. */
  exitCode: number | null;
  durationMs: number;
}

export interface Runner {
  readonly language: LanguageInfo;
  /** Starts loading the runtime ahead of the first run. */
  warmUp(): void;
  /** Runs a program. Rejects only on infrastructure errors. */
  run(request: RunRequest, sink: OutputSink): Promise<RunResult>;
  /** Records the steps of a program. Not all languages support this. */
  trace?(request: TraceRequest): Promise<Trace | "invalid" | "stopped">;
  /** Stops the current run, if any; its run() promise then resolves as "stopped". */
  stop(): void;
}

export function exitSummary(exitCode: number | null): string {
  return exitCode === null ? "terminated" : exitCode === 0 ? "finished" : "ended with exit code " + exitCode;
}

export function stoppedResult(durationMs: number): RunResult {
  return { ok: false, summary: "stopped", exitCode: null, durationMs };
}
