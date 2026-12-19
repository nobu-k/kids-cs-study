/**
 * Entry point of the web UI: navigation, the current section and running code.
 *
 * The same UI is used by both versions of cs-study. Which languages can run
 * depends on the environment (see api.ts): Python always runs in the browser;
 * other languages (Rust) run only when the page is served by the local server.
 */
import { ANIMATIONS } from "./animation/catalog.js";
import { AnimationPlayer } from "./animation/player.js";
import { detectEnvironment, saveToken, type Environment } from "./api.js";
import { ChartView } from "./chart.js";
import { create } from "./dom.js";
import { HelpView } from "./help.js";
import { HomeView } from "./home.js";
import { loadTopics, starterCode, testNames, testTitle, type Section, type Segment, type Topic } from "./lessons.js";
import { MeasurementSink } from "./measurements.js";
import { linkTo, Navigation, placesOf, type Place } from "./navigation.js";
import { OutputView } from "./output.js";
import { ProgramView } from "./program_view.js";
import { progress } from "./progress.js";
import { PythonRunner, type RuntimeState } from "./python_runner.js";
import { SqlRunner } from "./sql_runner.js";
import { review } from "./review.js";
import { changeAddress, currentPath, onLink } from "./router.js";
import type { OutputSink, RunResult, Runner } from "./runner.js";
import { ServerRunner } from "./server_runner.js";
import { StepView } from "./steps/step_view.js";
import type { Trace } from "./steps/trace.js";
import { storage } from "./storage.js";

/** Languages sections may have code for, in display order. */
const LANGUAGE_NAMES: ReadonlyArray<readonly [id: string, name: string]> = [
  ["python", "Python"],
  ["rust", "Rust"],
  ["sql", "SQL"],
];

/** After this time, the status line counts the seconds, and tells what to do if the program never ends. */
const LONG_RUN_MS = 3_000;

interface Elements {
  mode: HTMLElement;
  progress: HTMLElement;
  notice: HTMLElement;
  menu: HTMLButtonElement;
  sidebar: HTMLElement;
  home: HTMLElement;
  lesson: HTMLElement;
  neighbors: HTMLElement;
  place: HTMLElement;
  title: HTMLElement;
  description: HTMLElement;
  animation: HTMLElement;
  language: HTMLSelectElement;
  languageNote: HTMLElement;
  program: HTMLElement;
  stdin: HTMLTextAreaElement;
  run: HTMLButtonElement;
  step: HTMLButtonElement;
  steps: HTMLElement;
  stop: HTMLButtonElement;
  measure: HTMLButtonElement;
  reset: HTMLButtonElement;
  status: HTMLElement;
  help: HTMLElement;
  solved: HTMLElement;
  output: HTMLElement;
  chart: HTMLElement;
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
    progress: byId("progress"),
    notice: byId("notice"),
    menu: byId<HTMLButtonElement>("menu"),
    sidebar: byId("sidebar"),
    home: byId("home"),
    lesson: byId("lesson"),
    neighbors: byId("neighbors"),
    place: byId("lesson-place"),
    title: byId("lesson-title"),
    description: byId("lesson-description"),
    animation: byId("animation"),
    language: byId<HTMLSelectElement>("language"),
    languageNote: byId("language-note"),
    program: byId("program"),
    stdin: byId<HTMLTextAreaElement>("stdin"),
    run: byId<HTMLButtonElement>("run"),
    step: byId<HTMLButtonElement>("step"),
    steps: byId("steps"),
    stop: byId<HTMLButtonElement>("stop"),
    measure: byId<HTMLButtonElement>("measure"),
    reset: byId<HTMLButtonElement>("reset"),
    status: byId("status"),
    help: byId("help"),
    solved: byId("solved"),
    output: byId("output"),
    chart: byId("chart"),
  };
}

function languageName(id: string): string {
  return LANGUAGE_NAMES.find(([known]) => known === id)?.[1] ?? id;
}

function formatDuration(ms: number): string {
  return ms < 1000 ? Math.round(ms) + " ms" : (ms / 1000).toFixed(2) + " s";
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

class App {
  private readonly ui: Elements;
  private readonly places: Place[];
  private readonly navigation: Navigation;
  private readonly home: HomeView;
  private readonly runners = new Map<string, Runner>();
  private readonly output: OutputView;
  private readonly program: ProgramView;
  private readonly animation: AnimationPlayer;
  private readonly help: HelpView;
  private readonly chart: ChartView;
  private readonly steps: StepView;
  private place: Place;
  private language = "";
  /** The code that was discarded by the last reset. */
  private discarded: string | null = null;
  private running: Runner | null = null;
  /** Status line text describing the Python runtime (loading / ready / failed). */
  private pythonStatus = "";
  /** Whether the browser can keep a copy of the site, which has not happened yet. */
  private canWorkOffline = false;
  /** Whether the status line shows the result of a run (kept until the next change). */
  private showingResult = false;

  constructor(ui: Elements, topics: Topic[], environment: Environment) {
    this.ui = ui;
    this.places = placesOf(topics);
    this.navigation = new Navigation(ui.sidebar, this.places);
    this.home = new HomeView(ui.home, this.places, () => this.showHome());
    this.animation = new AnimationPlayer(ui.animation);
    this.help = new HelpView(ui.help);
    this.chart = new ChartView(ui.chart);
    this.output = new OutputView(ui.output, {
      onLine: (line) => this.program.showLine(line),
      onSteps: (title) => void this.stepThrough(title),
    });
    this.steps = new StepView(ui.steps, {
      onLine: (line) => this.program.markCurrent(line),
      onTest: (test) => void this.stepThrough(testTitle(test)),
      onShowLine: (line) => this.program.showLine(line),
    });
    this.program = new ProgramView(ui.program, {
      onEdit: () => {
        storage.set(this.codeKey(), this.program.exercise);
        this.forgetDiscarded();
        this.steps.hide();
      },
      onRun: () => void this.run(),
    });
    this.place = this.places[0] as Place;

    const python = new PythonRunner((state, detail) => this.onPythonState(state, detail));
    this.runners.set("python", python);
    this.runners.set("sql", new SqlRunner(python));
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
    this.bindEvents();
    this.showPlace();
  }

  private renderEnvironment(environment: Environment): void {
    const badge = this.ui.mode;
    switch (environment.kind) {
      case "local": {
        const languages = environment.capabilities.languages;
        badge.textContent =
          "Local version: Python, SQL (browser)" + languages.map((language) => ", " + language.name).join("");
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
        badge.textContent = "Web version: Python and SQL run in your browser";
        this.canWorkOffline = "serviceWorker" in navigator;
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

  private bindEvents(): void {
    window.addEventListener("popstate", () => this.turnPage());
    onLink((path) => {
      if (path !== "" && this.placeAt(path) === undefined) {
        return false;
      }
      if (path !== currentPath()) {
        changeAddress(path, "push");
        this.turnPage();
      }
      this.openMenu(false);
      return true;
    });
    this.ui.menu.addEventListener("click", () => this.openMenu(!this.ui.sidebar.classList.contains("open")));
    this.ui.language.addEventListener("change", () => {
      storage.set("language", this.ui.language.value);
      this.selectLanguage(this.ui.language.value);
    });
    this.ui.run.addEventListener("click", () => {
      void this.run();
    });
    this.ui.step.addEventListener("click", () => void this.stepThrough(this.interestingTest()));
    this.ui.stop.addEventListener("click", () => this.running?.stop());
    this.ui.measure.addEventListener("click", () => {
      void this.measure();
    });
    this.ui.reset.addEventListener("click", () => this.resetCode());
  }

  /** Shows or hides the list of sections. In wide windows it is always visible. */
  private openMenu(open: boolean): void {
    this.ui.sidebar.classList.toggle("open", open);
    this.ui.menu.setAttribute("aria-expanded", String(open));
  }

  private placeAt(path: string | null): Place | undefined {
    const formerly = ({ topic, section }: Place): boolean => section.formerly.some((id) => topic.id + "/" + id === path);
    return this.places.find((place) => place.path === path) ?? this.places.find(formerly);
  }

  /** Shows another page after the address has changed. */
  private turnPage(): void {
    this.showPlace();
    this.openMenu(false);
    window.scrollTo(0, 0);
  }

  /** Shows the section that the address names, or the start page. */
  private showPlace(): void {
    const path = currentPath();
    // The address of a topic leads to its first section.
    const place = this.placeAt(path) ?? this.places.find(({ topic }) => topic.id === path);
    const shown = place?.path ?? "";
    if (shown !== path || location.hash !== "") {
      changeAddress(shown, "replace");
    }
    this.ui.home.hidden = place !== undefined;
    this.ui.lesson.hidden = place === undefined;
    if (place === undefined) {
      this.showHome();
    } else {
      this.showSection(place);
    }
  }

  private showHome(): void {
    this.running?.stop();
    document.title = "cs-study";
    this.language = this.languageFor(this.places[0] as Place);
    this.navigation.select(null);
    this.showProgress();
    this.home.show(this.language, this.placeAt(storage.get("last")));
  }

  /** The language the student prefers, if the section has it. */
  private languageFor(place: Place): string {
    const languages = this.languagesOf(place.section);
    const preferred = storage.get("language");
    if (preferred !== null && languages.includes(preferred)) {
      return preferred;
    }
    return languages.find((id) => this.runners.has(id)) ?? languages[0] ?? "";
  }

  private showProgress(): void {
    // There are only some sections in SQL. They count for the language of all the others.
    const language = this.language === "sql" ? (storage.get("language") ?? "python") : this.language;
    this.navigation.update(language);
    const counts = LANGUAGE_NAMES.filter(([id]) => id !== "sql").map(([id, name]) => {
      const solved = this.places.filter((place) => progress.isSolved(place.path, id)).length;
      return { id, text: solved + " of " + this.places.length + " sections solved in " + name, solved };
    });
    const shown = counts.filter(({ id, solved }) => id === language || solved > 0);
    this.ui.progress.textContent = shown.map(({ text }, index) => (index === 0 ? text : text.replace(/ of.* in/, " in"))).join(", ");
  }

  private showSection(place: Place): void {
    this.running?.stop();
    this.place = place;
    storage.set("last", place.path);
    const section = place.section;
    document.title = section.title + " - " + place.topic.title + " - cs-study";
    this.ui.title.textContent = section.title;
    this.showSurroundings(place);
    // Trusted HTML: rendered from the section's Markdown at build time.
    this.ui.description.innerHTML = section.descriptionHtml;
    this.navigation.select(place.path);
    this.animation.show((section.animation !== null && ANIMATIONS[section.animation]) || null);

    const languages = this.languagesOf(section);
    this.ui.language.replaceChildren(
      ...languages.map((id) => {
        const option = document.createElement("option");
        option.value = id;
        option.textContent = this.languageLabel(id);
        return option;
      }),
    );
    this.ui.stdin.value = "";
    this.help.show(section.hintsHtml);
    this.selectLanguage(this.languageFor(place));
  }

  /** Shows where in the course the section is, and the way to the sections next to it. */
  private showSurroundings(place: Place): void {
    const { topic } = place;
    const number = topic.sections.indexOf(place.section) + 1;
    this.ui.place.textContent =
      topic.part + " › " + topic.title + " › Section " + number + " of " + topic.sections.length;
    if (number === 1 && topic.after.length > 0) {
      this.ui.place.append(create("br"), "Builds on ");
      topic.after.forEach((id, index) => {
        const first = this.places.find((other) => other.topic.id === id);
        this.ui.place.append(index === 0 ? "" : ", ", first === undefined ? id : linkTo(first, first.topic.title));
      });
    }

    const index = this.places.indexOf(place);
    const neighbor = (other: Place | undefined, before: string, after: string): Node => {
      if (other === undefined) {
        return create("span");
      }
      const name = (other.topic === topic ? "" : other.topic.title + " › ") + other.section.title;
      return linkTo(other, before + name + after);
    };
    this.ui.neighbors.replaceChildren(
      neighbor(this.places[index - 1], "← ", ""),
      neighbor(this.places[index + 1], "", " →"),
    );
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
    this.program.show(program, code, id, "Your " + languageName(id) + " code");
    // Most tests do not read any input.
    const tests = program.find((segment) => segment.kind === "tests");
    (this.ui.stdin.closest("details") as HTMLElement).hidden = this.language === "sql" || (tests !== undefined && !tests.code.includes("stdin"));
    this.help.setAnswer(this.place.section.answer[id], id);
    this.clearResults();
    this.forgetDiscarded();
    this.showProgress();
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
      this.setStatus(runner.language.location === "browser" ? this.pythonStatus : runner.language.version ?? "", "");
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

  /** Puts the original code back. Pressing the button a second time undoes this. */
  private resetCode(): void {
    const code = this.discarded;
    if (code !== null) {
      this.program.exercise = code;
      storage.set(this.codeKey(), code);
      this.forgetDiscarded();
      return;
    }
    const starter = starterCode(this.currentProgram());
    if (this.program.exercise !== starter) {
      this.discarded = this.program.exercise;
      this.ui.reset.textContent = "Undo reset";
    }
    storage.remove(this.codeKey());
    this.program.exercise = starter;
    this.clearResults();
  }

  private forgetDiscarded(): void {
    this.discarded = null;
    this.ui.reset.textContent = "Reset code";
  }

  /** The title of the test whose steps tell most: the first one that has failed or not ended. */
  private interestingTest(): string | null {
    const titles = testNames(this.currentProgram()).map(testTitle);
    const results = this.output.testResults;
    const problem = titles.find((title) => results.get(title) === false || (results.size > 0 && !results.has(title)));
    return problem ?? titles[0] ?? null;
  }

  /** Shows the steps of a test, or of the whole program if there are no tests. */
  private async stepThrough(title: string | null): Promise<void> {
    const runner = this.runners.get(this.language);
    if (runner?.trace === undefined || this.running !== null) {
      return;
    }
    const { place } = this;
    const names = testNames(this.currentProgram());
    const test = names.find((name) => testTitle(name) === title) ?? null;
    const [firstLine, lastLine] = this.program.exerciseLines;
    this.running = runner;
    this.updateButtons();
    this.setStatus("Running step by step...", "");
    this.showingResult = true;
    let trace: Trace | "invalid" | "stopped";
    try {
      trace = await runner.trace({ code: this.program.source, test, firstLine, lastLine });
    } catch (error) {
      this.output.write("stderr", errorMessage(error) + "\n");
      this.setStatus("error", "error");
      return;
    } finally {
      this.running = null;
      this.updateButtons();
      runner.warmUp();
    }
    if (place !== this.place) {
      return;
    }
    if (trace === "stopped") {
      this.setStatus("stopped", "");
    } else if (trace === "invalid") {
      // Running the program shows what is wrong.
      await this.run();
    } else {
      this.setStatus("", "");
      this.steps.show(trace, names, test);
    }
  }

  private clearResults(): void {
    this.steps.hide();
    this.output.clear();
    this.program.markErrors([]);
    this.chart.clear();
    this.ui.solved.hidden = true;
  }

  /** Runs the student's code with the tests. */
  private async run(): Promise<void> {
    const { place, language } = this;
    if (await this.execute(this.program.source, this.output)) {
      progress.markSolved(place.path, language);
      review.plan(place.path, new Date());
      this.showProgress();
      this.showSolved(place);
    }
  }

  /** Runs the student's code with the section's measurements and draws a chart. */
  private async measure(): Promise<void> {
    const measurements = this.place.section.measure[this.language];
    if (measurements === undefined) {
      return;
    }
    const sink = new MeasurementSink(this.output, () => this.chart.show(sink.measurements));
    const ok = await this.execute(this.program.sourceWith(measurements), sink);
    sink.finish();
    if (!ok) {
      this.output.write("info", "Measuring works best when your code passes the tests. Try Run first.\n");
    }
    this.ui.chart.scrollIntoView({ block: "nearest" });
  }

  /** Runs a program, and returns whether it was successful. */
  private async execute(code: string, sink: OutputSink): Promise<boolean> {
    const runner = this.runners.get(this.language);
    if (runner === undefined || this.running !== null) {
      return false;
    }
    this.running = runner;
    this.updateButtons();
    this.clearResults();
    this.showingResult = true;
    this.setStatus("Running...", "");
    const started = performance.now();
    const clock = window.setInterval(() => {
      const elapsed = performance.now() - started;
      if (elapsed >= LONG_RUN_MS) {
        this.setStatus("Running for " + Math.floor(elapsed / 1000) + " s. If it takes too long, press Stop.", "");
      }
    }, 500);
    try {
      const result = await runner.run({ code, stdin: this.ui.stdin.value }, sink);
      this.setStatus(this.summary(result) + " (" + formatDuration(result.durationMs) + ")", result.ok ? "ok" : "error");
      return result.ok;
    } catch (error) {
      this.output.write("stderr", errorMessage(error) + "\n");
      this.setStatus("error", "error");
      return false;
    } finally {
      window.clearInterval(clock);
      this.running = null;
      this.updateButtons();
      this.program.markErrors(this.output.errorLines);
      this.output.finish();
      this.ui.output.scrollIntoView({ block: "nearest" });
      // After "Stop" the Python worker is restarted; get it ready again.
      runner.warmUp();
    }
  }

  private summary(result: RunResult): string {
    const tests = this.output.testCounts;
    if (tests === null || result.exitCode === null) {
      return result.summary;
    }
    return (tests.passed === tests.all ? "all " : tests.passed + " of ") + tests.all + " tests passed";
  }

  private showSolved(place: Place): void {
    if (place !== this.place) {
      return;
    }
    const next = this.places[this.places.indexOf(place) + 1];
    const isExercise = this.language in place.section.answer;
    const message = create("span", "", isExercise ? "✓ Solved!" : "✓ Done!");
    this.ui.solved.replaceChildren(message);
    if (next !== undefined) {
      const name = (next.topic === place.topic ? "" : next.topic.title + " › ") + next.section.title;
      this.ui.solved.append(" ", linkTo(next, "Next: " + name));
    } else {
      this.ui.solved.append(" That was the last section.");
    }
    if (isExercise) {
      const compare = create("button", "", "Compare with another answer");
      compare.type = "button";
      compare.addEventListener("click", () => this.help.showAnswer());
      this.ui.solved.append(" ", compare);
    }
    this.ui.solved.hidden = false;
  }

  private updateButtons(): void {
    this.ui.run.disabled = !this.runners.has(this.language) || this.running !== null;
    const canStep = this.runners.get(this.language)?.trace !== undefined;
    this.output.canStep = canStep;
    this.ui.step.hidden = !canStep;
    this.ui.step.disabled = this.ui.run.disabled;
    this.ui.measure.disabled = this.ui.run.disabled;
    this.ui.measure.hidden = !(this.language in this.place.section.measure);
    this.ui.stop.disabled = this.running === null;
  }

  private onPythonState(state: RuntimeState, detail: string): void {
    switch (state) {
      case "loading":
        this.pythonStatus = "Loading Python...";
        break;
      case "ready":
        this.pythonStatus = detail + " ready";
        this.prepareOfflineUse();
        break;
      case "failed":
        this.pythonStatus = "Python failed to load: " + detail;
        break;
    }
    if (this.runners.get(this.language)?.language.location === "browser" && this.running === null && !this.showingResult) {
      this.setStatus(this.pythonStatus, state === "failed" ? "error" : "");
    }
  }

  /**
   * Keeps a copy of the site for the next time, see service_worker.ts. That happens
   * after Python was loaded, so nothing has to be loaded twice.
   */
  private prepareOfflineUse(): void {
    if (!this.canWorkOffline) {
      return;
    }
    this.canWorkOffline = false;
    navigator.serviceWorker.register("service_worker.js").then(
      () => (this.ui.mode.title = "It also works without an internet connection now."),
      () => undefined,
    );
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
