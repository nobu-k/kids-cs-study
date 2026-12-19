import type { ApiClient } from "./api.js";
import {
  exitSummary,
  stoppedResult,
  type LanguageInfo,
  type OutputSink,
  type RunRequest,
  type RunResult,
  type Runner,
} from "./runner.js";

/** Runs code on the local server (POST api/run); used for compiled languages such as Rust. */
export class ServerRunner implements Runner {
  readonly language: LanguageInfo;
  private readonly api: ApiClient;
  private controller: AbortController | null = null;

  constructor(language: LanguageInfo, api: ApiClient) {
    this.language = language;
    this.api = api;
  }

  warmUp(): void {}

  async run(request: RunRequest, sink: OutputSink): Promise<RunResult> {
    const controller = new AbortController();
    this.controller = controller;
    const started = performance.now();
    sink.wait("Compiling and running on the local server...");
    try {
      const outcome = await this.api.run(
        { language: this.language.id, code: request.code, stdin: request.stdin },
        controller.signal,
      );
      if (outcome.phase === "compile") {
        sink.write("stderr", outcome.compilerOutput);
        return {
          ok: false,
          summary: outcome.timedOut ? "compilation timed out" : "compile error",
          exitCode: outcome.exitCode,
          durationMs: outcome.durationMs,
        };
      }
      sink.write("info", outcome.compilerOutput);
      sink.write("stdout", outcome.stdout);
      sink.write("stderr", outcome.stderr);
      if (outcome.truncated) {
        sink.write("info", "\n[output truncated]\n");
      }
      let summary = exitSummary(outcome.exitCode);
      if (outcome.timedOut) {
        summary = "time limit exceeded";
        sink.write("info", "The program was stopped because it ran for too long. Either it never ends, or it needs a faster algorithm.\n");
      } else if (outcome.signal !== null) {
        summary = "killed by signal " + outcome.signal;
      }
      return {
        ok: !outcome.timedOut && outcome.exitCode === 0,
        summary,
        exitCode: outcome.exitCode,
        durationMs: outcome.durationMs,
      };
    } catch (error) {
      if (controller.signal.aborted) {
        return stoppedResult(performance.now() - started);
      }
      throw error;
    } finally {
      if (this.controller === controller) {
        this.controller = null;
      }
    }
  }

  stop(): void {
    this.controller?.abort();
  }
}
