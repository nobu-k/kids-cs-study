/**
 * Entry point of the web UI: navigation, the current section and running code.
 *
 * The same UI is used by both versions of cs-study. Which languages can run
 * depends on the environment (see api.ts): Python always runs in the browser;
 * other languages (Rust) run only when the page is served by the local server.
 */
import { detectEnvironment, saveToken, type Environment } from "./api.js";
import { loadTopics, starterCode, type Section, type Segment, type Topic } from "./lessons.js";
import { ProgramView } from "./program_view.js";
import { PythonRunner, type RuntimeState } from "./python_runner.js";
import type { OutputSink, OutputStream, Runner } from "./runner.js";
import { ServerRunner } from "./server_runner.js";

/** Languages sections may have code for, in display order. */
const LANGUAGE_NAMES: ReadonlyArray<readonly [id: string, name: string]> = [
  ["python", "Python"],
  ["rust", "Rust"],
];

/** The output panel keeps at most this many characters. */
const MAX_OUTPUT_CHARS = 200_000;

interface Elements {
  mode: HTMLElement;
  notice: HTMLElement;
  lessonList: HTMLElement;
  title: HTMLElement;
  description: HTMLElement;
  language: HTMLSelectElement;
  languageNote: HTMLElement;
  program: HTMLElement;
  stdin: HTMLTextAreaElement;
  run: HTMLButtonElement;
  stop: HTMLButtonElement;
  reset: HTMLButtonElement;
  status: HTMLElement;
  output: HTMLElement;
}

function byId<T extends HTMLElement = HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (element === null) {
    throw new Error("Missing element #" + id);
  }
  return element as T;
}

function getElements(): Elements {
  return {
    mode: byId("mode"),
    notice: byId("notice"),
    lessonList: byId("lesson-list"),
    title: byId("lesson-title"),
    description: byId("lesson-description"),
    language: byId<HTMLSelectElement>("language"),
    languageNote: byId("language-note"),
    program: byId("program"),
    stdin: byId<HTMLTextAreaElement>("stdin"),
    run: byId<HTMLButtonElement>("run"),
    stop: byId<HTMLButtonElement>("stop"),
    reset: byId<HTMLButtonElement>("reset"),
    status: byId("status"),
    output: byId("output"),
  };
}

/** localStorage, tolerating browsers where it is unavailable. */
const storage = {
  get(key: string): string | null {
    try {
      return localStorage.getItem("cs-study." + key);
    } catch {
      return null;
    }
  },
  set(key: string, value: string): void {
    try {
      localStorage.setItem("cs-study." + key, value);
    } catch {
      // Not persisted.
    }
  },
  remove(key: string): void {
    try {
      localStorage.removeItem("cs-study." + key);
    } catch {
      // Nothing to remove.
    }
  },
};

function languageName(id: string): string {
  return LANGUAGE_NAMES.find(([known]) => known === id)?.[1] ?? id;
}

function formatDuration(ms: number): string {
  return ms < 1000 ? Math.round(ms) + " ms" : (ms / 1000).toFixed(2) + " s";
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The output panel. Consecutive text of the same stream shares one <span>. */
class OutputView implements OutputSink {
  private readonly root: HTMLElement;
  private length = 0;
  private full = false;
  private lastStream: OutputStream | null = null;
  private lastSpan: HTMLSpanElement | null = null;

  constructor(root: HTMLElement) {
    this.root = root;
  }

  clear(): void {
    this.root.replaceChildren();
    this.length = 0;
    this.full = false;
    this.lastStream = null;
    this.lastSpan = null;
  }

  write(stream: OutputStream, text: string): void {
    if (text === "" || this.full) {
      return;
    }
    const room = MAX_OUTPUT_CHARS - this.length;
    if (text.length > room) {
      this.append(stream, text.slice(0, room));
      this.append("info", "\n[output truncated]\n");
      this.full = true;
      return;
    }
    this.append(stream, text);
    this.length += text.length;
  }

  private append(stream: OutputStream, text: string): void {
    if (this.lastSpan === null || this.lastStream !== stream) {
      this.lastSpan = document.createElement("span");
      this.lastSpan.className = "stream-" + stream;
      this.lastStream = stream;
      this.root.append(this.lastSpan);
    }
    this.lastSpan.append(text);
    this.root.scrollTop = this.root.scrollHeight;
  }
}

/** A section together with the topic it belongs to. */
interface Place {
  topic: Topic;
  section: Section;
  /** Identifies the section in URLs and in localStorage. */
  path: string;
}

class App {
  private readonly ui: Elements;
  private readonly topics: Topic[];
  private readonly places: Place[];
  private readonly runners = new Map<string, Runner>();
  private readonly output: OutputView;
  private readonly program: ProgramView;
  private place: Place;
  private language = "";
  private running: Runner | null = null;
  /** Status line text describing the Python runtime (loading / ready / failed). */
  private pythonStatus = "";
  /** Whether the status line shows the result of a run (kept until the next change). */
  private showingResult = false;

  constructor(ui: Elements, topics: Topic[], environment: Environment) {
    this.ui = ui;
    this.topics = topics;
    this.places = topics.flatMap((topic) =>
      topic.sections.map((section) => ({ topic, section, path: topic.id + "/" + section.id })),
    );
    this.output = new OutputView(ui.output);
    this.program = new ProgramView(ui.program, {
      onEdit: () => storage.set(this.codeKey(), this.program.exercise),
      onRun: () => void this.run(),
    });
    this.place = this.places[0] as Place;

    this.runners.set("python", new PythonRunner((state, detail) => this.onPythonState(state, detail)));
    if (environment.kind === "local") {
      for (const language of environment.capabilities.languages) {
        const info = {
          id: language.id,
          name: language.name,
          location: "local-server" as const,
          version: language.version,
        };
        this.runners.set(language.id, new ServerRunner(info, environment.api));
      }
    }

    this.renderEnvironment(environment);
    this.renderNavigation();
    this.bindEvents();
    this.showSection(this.placeFromHash() ?? this.place);
  }

  private renderEnvironment(environment: Environment): void {
    const badge = this.ui.mode;
    switch (environment.kind) {
      case "local": {
        const languages = environment.capabilities.languages;
        badge.textContent =
          "Local version: Python (browser)" + languages.map((language) => ", " + language.name).join("");
        badge.title = languages.map((language) => language.version).join("\n");
        badge.classList.add("local");
        break;
      }
      case "local-unauthorized":
        badge.textContent = "Local version: not connected";
        badge.classList.add("warning");
        this.showTokenForm();
        break;
      case "web":
        badge.textContent = "Web version: Python runs in your browser";
        break;
    }
  }

  private showTokenForm(): void {
    const text = document.createElement("p");
    text.textContent =
      "This page is served by the cs-study local server, but without a valid access token only Python can run. " +
      "Open the URL printed by the server (it ends with #token=...), or paste the token here:";
    const input = document.createElement("input");
    input.type = "text";
    input.autocomplete = "off";
    input.placeholder = "access token";
    input.setAttribute("aria-label", "Access token");
    const button = document.createElement("button");
    button.type = "submit";
    button.textContent = "Connect";
    const form = document.createElement("form");
    form.append(input, button);
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      if (input.value.trim() !== "") {
        saveToken(input.value);
        location.reload();
      }
    });
    this.ui.notice.replaceChildren(text, form);
    this.ui.notice.hidden = false;
  }

  private renderNavigation(): void {
    const children = this.topics.map((topic) => {
      const heading = document.createElement("summary");
      heading.textContent = topic.title;
      heading.title = topic.summary;
      const list = document.createElement("ol");
      const places = this.places.filter((place) => place.topic === topic);
      list.append(
        ...places.map(({ section, path }, index) => {
          const link = document.createElement("a");
          link.href = "#section=" + path;
          link.textContent = index + 1 + ". " + section.title;
          link.title = section.summary;
          link.dataset.path = path;
          const item = document.createElement("li");
          item.append(link);
          return item;
        }),
      );
      const details = document.createElement("details");
      details.append(heading, list);
      return details;
    });
    this.ui.lessonList.replaceChildren(...children);
  }

  private bindEvents(): void {
    window.addEventListener("hashchange", () => {
      const place = this.placeFromHash();
      if (place !== undefined && place !== this.place) {
        this.showSection(place);
        window.scrollTo(0, 0);
      }
    });
    this.ui.language.addEventListener("change", () => {
      storage.set("language", this.ui.language.value);
      this.selectLanguage(this.ui.language.value);
    });
    this.ui.run.addEventListener("click", () => {
      void this.run();
    });
    this.ui.stop.addEventListener("click", () => this.running?.stop());
    this.ui.reset.addEventListener("click", () => this.resetCode());
  }

  private placeFromHash(): Place | undefined {
    const path = new URLSearchParams(location.hash.slice(1)).get("section");
    return this.places.find((place) => place.path === path);
  }

  private showSection(place: Place): void {
    this.running?.stop();
    this.place = place;
    const section = place.section;
    document.title = section.title + " - " + place.topic.title + " - cs-study";
    this.ui.title.textContent = section.title;
    // Trusted HTML: rendered from the section's Markdown at build time.
    this.ui.description.innerHTML = section.descriptionHtml;
    for (const link of this.ui.lessonList.querySelectorAll<HTMLAnchorElement>("a")) {
      if (link.dataset.path === place.path) {
        link.setAttribute("aria-current", "page");
        link.closest("details")?.setAttribute("open", "");
      } else {
        link.removeAttribute("aria-current");
      }
    }

    const languages = this.languagesOf(section);
    this.ui.language.replaceChildren(
      ...languages.map((id) => {
        const option = document.createElement("option");
        option.value = id;
        option.textContent = this.languageLabel(id);
        return option;
      }),
    );
    const preferred = storage.get("language");
    const runnable = languages.filter((id) => this.runners.has(id));
    const language =
      preferred !== null && languages.includes(preferred) ? preferred : (runnable[0] ?? languages[0] ?? "");
    this.ui.stdin.value = "";
    this.selectLanguage(language);
  }

  private languagesOf(section: Section): string[] {
    const known = LANGUAGE_NAMES.map(([id]) => id).filter((id) => id in section.code);
    const others = Object.keys(section.code)
      .filter((id) => !known.includes(id))
      .sort();
    return known.concat(others);
  }

  private languageLabel(id: string): string {
    const runner = this.runners.get(id);
    if (runner === undefined) {
      return languageName(id) + " (local version only)";
    }
    return languageName(id) + (runner.language.location === "browser" ? " (in your browser)" : " (on the local server)");
  }

  private selectLanguage(id: string): void {
    this.running?.stop();
    this.language = id;
    this.ui.language.value = id;
    const program = this.currentProgram();
    const code = storage.get(this.codeKey()) ?? starterCode(program);
    this.program.show(program, code, "Your " + languageName(id) + " code");
    this.output.clear();
    this.showingResult = false;

    const runner = this.runners.get(id);
    if (runner === undefined) {
      this.ui.languageNote.textContent =
        languageName(id) +
        " programs run only in the local version of cs-study, a container you start on your own computer. " +
        "You can still read and edit the code here.";
      this.ui.languageNote.hidden = false;
      this.setStatus("", "");
    } else {
      this.ui.languageNote.hidden = true;
      this.setStatus(id === "python" ? this.pythonStatus : runner.language.version ?? "", "");
      runner.warmUp();
    }
    this.updateButtons();
  }

  private currentProgram(): Segment[] {
    return this.place.section.code[this.language] ?? [];
  }

  private codeKey(): string {
    return "code." + this.place.path + "." + this.language;
  }

  private resetCode(): void {
    storage.remove(this.codeKey());
    this.program.exercise = starterCode(this.currentProgram());
    this.output.clear();
  }

  private async run(): Promise<void> {
    const runner = this.runners.get(this.language);
    if (runner === undefined || this.running !== null) {
      return;
    }
    this.running = runner;
    this.updateButtons();
    this.output.clear();
    this.showingResult = true;
    this.setStatus("Running...", "");
    try {
      const result = await runner.run({ code: this.program.source, stdin: this.ui.stdin.value }, this.output);
      this.setStatus(result.summary + " (" + formatDuration(result.durationMs) + ")", result.ok ? "ok" : "error");
    } catch (error) {
      this.output.write("stderr", errorMessage(error) + "\n");
      this.setStatus("error", "error");
    } finally {
      this.running = null;
      this.updateButtons();
      this.ui.output.scrollIntoView({ block: "nearest" });
      // After "Stop" the Python worker is restarted; get it ready again.
      runner.warmUp();
    }
  }

  private updateButtons(): void {
    this.ui.run.disabled = !this.runners.has(this.language) || this.running !== null;
    this.ui.stop.disabled = this.running === null;
  }

  private onPythonState(state: RuntimeState, detail: string): void {
    switch (state) {
      case "loading":
        this.pythonStatus = "Loading Python...";
        break;
      case "ready":
        this.pythonStatus = detail + " ready";
        break;
      case "failed":
        this.pythonStatus = "Python failed to load: " + detail;
        break;
    }
    if (this.language === "python" && this.running === null && !this.showingResult) {
      this.setStatus(this.pythonStatus, state === "failed" ? "error" : "");
    }
  }

  private setStatus(text: string, kind: "" | "ok" | "error"): void {
    this.ui.status.textContent = text;
    this.ui.status.className = kind === "" ? "status" : "status " + kind;
  }
}

async function main(): Promise<void> {
  const ui = getElements();
  try {
    const [topics, environment] = await Promise.all([loadTopics("lessons.json"), detectEnvironment()]);
    new App(ui, topics, environment);
  } catch (error) {
    ui.title.textContent = "cs-study failed to start";
    ui.description.textContent = errorMessage(error);
  }
}

void main();
