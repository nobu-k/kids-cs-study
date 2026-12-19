import type { PythonRunner } from "./python_runner.js";
import type { LanguageInfo, OutputSink, Runner, RunRequest, RunResult } from "./runner.js";
import { sqlProgram } from "./sql_program.js";

/** Runs SQL in the browser, with the database engine that is a part of Python. */
export class SqlRunner implements Runner {
  readonly language: LanguageInfo = { id: "sql", name: "SQL", location: "browser" };
  private readonly python: PythonRunner;

  constructor(python: PythonRunner) {
    this.python = python;
  }

  warmUp(): void {
    this.python.warmUp();
  }

  run(request: RunRequest, sink: OutputSink): Promise<RunResult> {
    return this.python.run({ ...request, code: sqlProgram(request.code) }, sink);
  }

  stop(): void {
    this.python.stop();
  }
}
