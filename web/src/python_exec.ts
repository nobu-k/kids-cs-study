/**
 * Runs Python source code in a loaded Pyodide instance and captures its output.
 *
 * Used both by the browser's Web Worker (python_worker.ts) and by the Node.js
 * tests (//web:python_exec_test and the content's *_python_test), so Bazel tests
 * the exact code path the browser uses.
 */
import type { PyodideInterface } from "pyodide";

export interface PythonRun {
  code: string;
  stdin: string;
  onStdout(text: string): void;
  onStderr(text: string): void;
}

/**
 * Python helper that executes the code as the __main__ module in a fresh
 * namespace and turns the outcome into an exit code, like `python main.py`.
 */
const HARNESS = [
  "import sys as _cs_sys",
  "import traceback as _cs_traceback",
  "",
  "def _cs_study_run(source):",
  "    namespace = {'__name__': '__main__'}",
  "    try:",
  "        exec(compile(source, 'main.py', 'exec'), namespace)",
  "        return 0",
  "    except SystemExit as exc:",
  "        code = exc.code",
  "        if code is None:",
  "            return 0",
  "        if isinstance(code, int):",
  "            return code",
  "        print(code, file=_cs_sys.stderr)",
  "        return 1",
  "    except BaseException as exc:",
  "        # Hide this helper's own frame from the traceback.",
  "        _cs_traceback.print_exception(type(exc), exc, exc.__traceback__.tb_next)",
  "        return 1",
  "    finally:",
  "        _cs_sys.stdout.flush()",
  "        _cs_sys.stderr.flush()",
].join("\n");

/** Defines the helper in a freshly loaded Pyodide instance. */
export function installHarness(pyodide: PyodideInterface): void {
  pyodide.runPython(HARNESS);
}

/**
 * Runs `run.code` synchronously and returns its exit code. Standard input is
 * served from `run.stdin`; reading past its end is end-of-file.
 */
export function runPython(pyodide: PyodideInterface, run: PythonRun): number {
  const input = new TextEncoder().encode(run.stdin);
  let offset = 0;
  pyodide.setStdin({
    read(buffer: Uint8Array): number {
      const count = Math.min(buffer.length, input.length - offset);
      buffer.set(input.subarray(offset, offset + count));
      offset += count;
      return count;
    },
  });
  pyodide.setStdout({ write: decodingWriter(run.onStdout) });
  pyodide.setStderr({ write: decodingWriter(run.onStderr) });

  const entry = pyodide.globals.get("_cs_study_run");
  try {
    return Number(entry(run.code));
  } finally {
    entry.destroy();
  }
}

function decodingWriter(emit: (text: string) => void): (buffer: Uint8Array) => number {
  const decoder = new TextDecoder();
  return (buffer) => {
    const text = decoder.decode(buffer, { stream: true });
    if (text) {
      emit(text);
    }
    return buffer.length;
  };
}
