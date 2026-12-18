/**
 * Client for the local server's API, and detection of the version the page is
 * served by.
 *
 * The same static files are used by both versions. On static hosting (the pure
 * web version) GET api/capabilities fails, so only the in-browser languages are
 * offered. The local server answers it and lists the extra languages it runs.
 */

export interface ServerLanguage {
  id: string;
  name: string;
  version: string;
}

export interface Capabilities {
  mode: "local";
  languages: ServerLanguage[];
}

export interface ServerRunRequest {
  language: string;
  code: string;
  stdin: string;
}

/** The body of a POST api/run response (see //server:src/rust_runner.rs). */
export interface ServerRunOutcome {
  phase: "compile" | "run";
  exitCode: number | null;
  signal: number | null;
  timedOut: boolean;
  stdout: string;
  stderr: string;
  compilerOutput: string;
  truncated: boolean;
  durationMs: number;
}

export class ApiError extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.status = status;
  }
}

export class ApiClient {
  private readonly token: string;

  constructor(token: string) {
    this.token = token;
  }

  capabilities(): Promise<Capabilities> {
    return this.request<Capabilities>("api/capabilities", { method: "GET" });
  }

  run(request: ServerRunRequest, signal?: AbortSignal): Promise<ServerRunOutcome> {
    const init: RequestInit = {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(request),
    };
    if (signal !== undefined) {
      init.signal = signal;
    }
    return this.request<ServerRunOutcome>("api/run", init);
  }

  private async request<T>(path: string, init: RequestInit): Promise<T> {
    const headers = new Headers(init.headers);
    headers.set("Authorization", "Bearer " + this.token);
    const response = await fetch(path, { ...init, headers, cache: "no-store" });
    if (!response.ok) {
      let message = "HTTP " + response.status;
      try {
        const body = (await response.json()) as { error?: string };
        if (body.error) {
          message = body.error;
        }
      } catch {
        // Not a JSON error from our server.
      }
      throw new ApiError(message, response.status);
    }
    return (await response.json()) as T;
  }
}

export type Environment =
  | { kind: "web" }
  | { kind: "local"; api: ApiClient; capabilities: Capabilities }
  | { kind: "local-unauthorized" };

const TOKEN_KEY = "cs-study.token";

/**
 * Returns the access token. A token in the URL fragment (#token=..., printed by
 * the local server) is remembered and removed from the address bar.
 */
export function takeToken(): string | null {
  const params = new URLSearchParams(location.hash.slice(1));
  const token = params.get("token");
  if (token) {
    saveToken(token);
    params.delete("token");
    const rest = params.toString();
    history.replaceState(null, "", location.pathname + location.search + (rest ? "#" + rest : ""));
    return token;
  }
  try {
    return localStorage.getItem(TOKEN_KEY);
  } catch {
    return null;
  }
}

export function saveToken(token: string): void {
  try {
    localStorage.setItem(TOKEN_KEY, token.trim());
  } catch {
    // Storage may be unavailable (e.g. disabled cookies); the token then lasts for this page only.
  }
}

/** Finds out whether the page is served by the local server. */
export async function detectEnvironment(): Promise<Environment> {
  const api = new ApiClient(takeToken() ?? "");
  try {
    const capabilities = await api.capabilities();
    return capabilities.mode === "local" ? { kind: "local", api, capabilities } : { kind: "web" };
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) {
      return { kind: "local-unauthorized" };
    }
    return { kind: "web" };
  }
}
