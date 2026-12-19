/**
 * Web Worker hosting Pyodide. Running Python here keeps the page responsive,
 * and a runaway program is stopped by terminating the worker.
 */
import type { PyodideInterface } from "pyodide";
import { installHarness, runPython, tracePython } from "./python_exec.js";
import type { OutputChunk, RunMessage, TraceMessage, WorkerRequest, WorkerResponse } from "./python_protocol.js";
import type { Trace } from "./steps/trace.js";

interface WorkerScope {
  postMessage(message: WorkerResponse): void;
  onmessage: ((event: MessageEvent<WorkerRequest>) => void) | null;
}

const scope = self as unknown as WorkerScope;

/** The Pyodide distribution is served next to the app, at <site>/pyodide/. */
const PYODIDE_URL = new URL("../pyodide/", import.meta.url).href;

/** How often buffered output is sent to the page while a program runs. */
const FLUSH_INTERVAL_MS = 50;

/**
 * The first pieces of output are sent at once. If the program does not end, the
 * page has to show everything that came before.
 */
const IMMEDIATE_PIECES = 2000;

/** Output beyond this many characters per run is dropped. */
const MAX_OUTPUT_CHARS = 1_000_000;

async function loadRuntime(): Promise<PyodideInterface> {
  const module = (await import(PYODIDE_URL + "pyodide.mjs")) as typeof import("pyodide");
  const pyodide = await module.loadPyodide({
    indexURL: PYODIDE_URL,
    env: { PYTHONUNBUFFERED: "1" },
  });
  installHarness(pyodide);
  return pyodide;
}

const runtime = loadRuntime();

runtime.then(
  (pyodide) => {
    const pythonVersion = String(pyodide.runPython("import sys; sys.version.split()[0]"));
    scope.postMessage({ type: "ready", pyodideVersion: pyodide.version, pythonVersion });
  },
  (error: unknown) => {
    scope.postMessage({ type: "load-failed", message: describe(error) });
  },
);

scope.onmessage = (event) => {
  const request = event.data;
  runtime.then(
    (pyodide) => (request.type === "run" ? execute(pyodide, request) : record(pyodide, request)),
    () => undefined,
  );
};

function record(pyodide: PyodideInterface, request: TraceMessage): void {
  let trace: Trace | null = null;
  try {
    trace = tracePython(pyodide, request);
  } catch {
    // Not a valid program. The page runs it to show what is wrong.
  }
  scope.postMessage({ type: "traced", id: request.id, trace });
}

function execute(pyodide: PyodideInterface, request: RunMessage): void {
  const output = new OutputBuffer(request.id);
  const started = performance.now();
  let exitCode: number;
  try {
    exitCode = runPython(pyodide, {
      code: request.code,
      stdin: request.stdin,
      onStdout: (text) => output.push("stdout", text),
      onStderr: (text) => output.push("stderr", text),
    });
  } catch (error) {
    output.push("stderr", describe(error) + "\n");
    exitCode = 1;
  }
  output.flush();
  scope.postMessage({
    type: "done",
    id: request.id,
    exitCode,
    durationMs: performance.now() - started,
  });
}

/** Batches output so that a program printing in a tight loop does not flood the page. */
class OutputBuffer {
  private chunks: OutputChunk[] = [];
  private lastFlush = performance.now();
  private total = 0;
  private pieces = 0;
  private readonly id: number;

  constructor(id: number) {
    this.id = id;
  }

  push(stream: OutputChunk["stream"], text: string): void {
    if (this.total >= MAX_OUTPUT_CHARS) {
      return;
    }
    this.total += text.length;
    if (this.total >= MAX_OUTPUT_CHARS) {
      text = text.slice(0, text.length - (this.total - MAX_OUTPUT_CHARS));
      this.append(stream, text);
      this.append("info", "\n[output limit reached; further output is discarded]\n");
    } else {
      this.append(stream, text);
    }
    this.pieces += 1;
    if (this.pieces <= IMMEDIATE_PIECES || performance.now() - this.lastFlush >= FLUSH_INTERVAL_MS) {
      this.flush();
    }
  }

  flush(): void {
    if (this.chunks.length > 0) {
      scope.postMessage({ type: "output", id: this.id, chunks: this.chunks });
      this.chunks = [];
    }
    this.lastFlush = performance.now();
  }

  private append(stream: OutputChunk["stream"], text: string): void {
    const last = this.chunks[this.chunks.length - 1];
    if (last !== undefined && last.stream === stream) {
      last.text += text;
    } else {
      this.chunks.push({ stream, text });
    }
  }
}

function describe(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
