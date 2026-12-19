import type { WorkerRequest, WorkerResponse } from "./python_protocol.js";
import type { Trace, TraceRequest } from "./steps/trace.js";
import {
  exitSummary,
  stoppedResult,
  type LanguageInfo,
  type OutputSink,
  type RunRequest,
  type RunResult,
  type Runner,
} from "./runner.js";

export type RuntimeState = "loading" | "ready" | "failed";

interface ActiveRun {
  id: number;
  sink: OutputSink;
  started: number;
  resolve(result: RunResult): void;
}

interface ActiveTrace {
  id: number;
  resolve(trace: Trace | "invalid" | "stopped"): void;
}

class StoppedError extends Error {
  constructor() {
    super("stopped");
  }
}

/** Runs Python in the browser with Pyodide, inside a Web Worker. */
export class PythonRunner implements Runner {
  readonly language: LanguageInfo = { id: "python", name: "Python", location: "browser" };

  private worker: Worker | null = null;
  private ready: Promise<void> | null = null;
  private loaded = false;
  private rejectReady: ((error: Error) => void) | null = null;
  private active: ActiveRun | null = null;
  private activeTrace: ActiveTrace | null = null;
  private nextId = 1;
  private readonly onStateChange: (state: RuntimeState, detail: string) => void;

  /** `onStateChange` is told when the Python runtime is loading, ready or failed. */
  constructor(onStateChange: (state: RuntimeState, detail: string) => void = () => {}) {
    this.onStateChange = onStateChange;
  }

  warmUp(): void {
    this.start().catch(() => undefined);
  }

  async run(request: RunRequest, sink: OutputSink): Promise<RunResult> {
    if (this.active !== null) {
      throw new Error("A Python program is already running.");
    }
    const started = performance.now();
    if (!this.loaded) {
      sink.write("info", "Loading Python...\n");
    }
    try {
      await this.start();
    } catch (error) {
      if (error instanceof StoppedError) {
        return stoppedResult(performance.now() - started);
      }
      throw error;
    }
    const worker = this.worker;
    if (worker === null) {
      return stoppedResult(performance.now() - started);
    }
    return new Promise<RunResult>((resolve) => {
      const id = this.nextId++;
      this.active = { id, sink, started, resolve };
      const message: WorkerRequest = { type: "run", id, code: request.code, stdin: request.stdin };
      worker.postMessage(message);
    });
  }

  async trace(request: TraceRequest): Promise<Trace | "invalid" | "stopped"> {
    try {
      await this.start();
    } catch (error) {
      if (error instanceof StoppedError) {
        return "stopped";
      }
      throw error;
    }
    return new Promise((resolve) => {
      const id = this.nextId++;
      this.activeTrace = { id, resolve };
      const message: WorkerRequest = { type: "trace", id, ...request };
      this.worker?.postMessage(message);
    });
  }

  stop(): void {
    const active = this.active;
    this.reset(new StoppedError());
    if (active !== null) {
      active.resolve(stoppedResult(performance.now() - active.started));
    }
  }

  /** Starts the worker (once) and resolves when Pyodide is loaded. */
  private start(): Promise<void> {
    if (this.ready !== null) {
      return this.ready;
    }
    this.onStateChange("loading", "");
    const worker = new Worker(new URL("./python_worker.js", import.meta.url), { type: "module" });
    this.worker = worker;
    const ready = new Promise<void>((resolve, reject) => {
      this.rejectReady = reject;
      worker.onmessage = (event: MessageEvent<WorkerResponse>) => {
        this.handle(event.data, resolve);
      };
      worker.onerror = (event: ErrorEvent) => {
        event.preventDefault();
        this.fail("The Python worker crashed: " + (event.message || "unknown error"));
      };
    });
    this.ready = ready;
    ready.then(
      () => this.onStateChange("ready", this.language.version ?? ""),
      (error: unknown) => {
        if (!(error instanceof StoppedError)) {
          this.onStateChange("failed", error instanceof Error ? error.message : String(error));
        }
      },
    );
    return ready;
  }

  private handle(message: WorkerResponse, resolveReady: () => void): void {
    switch (message.type) {
      case "ready":
        this.language.version =
          "Python " + message.pythonVersion + " (Pyodide " + message.pyodideVersion + ")";
        this.loaded = true;
        this.rejectReady = null;
        resolveReady();
        break;
      case "load-failed":
        this.fail("Failed to load Python: " + message.message);
        break;
      case "output":
        if (this.active?.id === message.id) {
          for (const chunk of message.chunks) {
            this.active.sink.write(chunk.stream, chunk.text);
          }
        }
        break;
      case "traced":
        if (this.activeTrace?.id === message.id) {
          const { resolve } = this.activeTrace;
          this.activeTrace = null;
          resolve(message.trace ?? "invalid");
        }
        break;
      case "done":
        if (this.active?.id === message.id) {
          const active = this.active;
          this.active = null;
          active.resolve({
            ok: message.exitCode === 0,
            summary: exitSummary(message.exitCode),
            exitCode: message.exitCode,
            durationMs: message.durationMs,
          });
        }
        break;
    }
  }

  /** Reports an infrastructure failure to the current run and resets the worker. */
  private fail(message: string): void {
    const active = this.active;
    this.reset(new Error(message));
    if (active !== null) {
      active.sink.write("stderr", message + "\n");
      active.resolve({
        ok: false,
        summary: "error",
        exitCode: null,
        durationMs: performance.now() - active.started,
      });
    }
  }

  /** Terminates the worker; the next run starts a fresh one. */
  private reset(reason: Error): void {
    this.worker?.terminate();
    this.worker = null;
    this.ready = null;
    this.loaded = false;
    this.active = null;
    this.activeTrace?.resolve("stopped");
    this.activeTrace = null;
    const rejectReady = this.rejectReady;
    this.rejectReady = null;
    rejectReady?.(reason);
  }
}
