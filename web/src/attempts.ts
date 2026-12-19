/**
 * Shows how long a test takes for inputs that get larger and larger (see
 * check_finishes in //content/harness). The last one may never finish: then, this
 * counts the seconds, and estimates how long it would take.
 */
import { create } from "./dom.js";
import { describeTime, forecast, isLongerThanTheUniverse, type Point } from "./forecast.js";

/** Programs that finish sooner do not need an estimate. */
const PATIENCE_MS = 10_000;
/** Somebody might wait for a shorter time. */
const HOPELESS_MS = 30 * 24 * 60 * 60 * 1000;

export class AttemptsView {
  readonly element = create("div", "attempts");
  private readonly rows = create("tbody");
  private readonly message = create("p", "attempts-message");
  private readonly points: Point[] = [];
  private current: { size: number; cell: HTMLElement; started: number } | null = null;
  private timer = 0;

  /** `name` says what the sizes are, e.g. "cities". */
  constructor(name: string) {
    const head = create("thead");
    const titles = create("tr");
    titles.append(create("th", "", name), create("th", "", "time"));
    head.append(titles);
    const table = create("table");
    table.append(head, this.rows);
    // Nobody wants to hear every second.
    this.element.setAttribute("aria-live", "off");
    this.message.hidden = true;
    this.element.append(table, this.message);
  }

  /** Is called when the program begins with an input of this size. */
  begin(size: number): void {
    this.stop();
    const row = create("tr", "running");
    const cell = create("td", "", "…");
    row.append(create("td", "", size.toLocaleString("en-US")), cell);
    this.rows.append(row);
    this.current = { size, cell, started: performance.now() };
    this.timer = setInterval(() => this.tick(), 200);
  }

  /** Is called when the program has finished it. */
  end(milliseconds: number): void {
    if (this.current === null) {
      return;
    }
    clearInterval(this.timer);
    this.points.push({ size: this.current.size, milliseconds });
    this.current.cell.textContent = describeTime(milliseconds);
    this.current.cell.parentElement?.classList.remove("running");
    this.current = null;
    this.message.hidden = true;
  }

  /** Is called when the test has ended. If it is still trying an input, there was an error. */
  endTest(): void {
    if (this.current !== null) {
      clearInterval(this.timer);
      this.current.cell.textContent = "failed";
      this.current.cell.parentElement?.classList.replace("running", "stopped");
      this.current = null;
      this.message.hidden = true;
    }
  }

  /** Is called when the program has ended, or was stopped. */
  stop(): void {
    if (this.current === null) {
      return;
    }
    clearInterval(this.timer);
    const elapsed = performance.now() - this.current.started;
    this.current.cell.textContent = elapsed < 1000 ? "not finished" : "stopped after " + describeTime(elapsed);
    this.current.cell.parentElement?.classList.replace("running", "stopped");
    this.estimate(elapsed, "would take");
    this.current = null;
  }

  private tick(): void {
    if (this.current === null) {
      return;
    }
    const elapsed = performance.now() - this.current.started;
    if (elapsed >= 1000) {
      this.current.cell.textContent = "running for " + Math.floor(elapsed / 1000) + " s";
      this.estimate(elapsed, "takes");
    }
  }

  private estimate(elapsed: number, verb: "takes" | "would take"): void {
    const expected = forecast(this.points, this.current?.size ?? 0)?.milliseconds ?? 0;
    if (expected < Math.max(PATIENCE_MS, elapsed)) {
      return;
    }
    const verdict = expected > HOPELESS_MS ? "nobody can wait that long" : "that is far too long";
    const advice = verb === "takes" ? "Press Stop when you have seen enough." : "The code may be correct, but " + verdict + ". It needs another idea.";
    const comparison = isLongerThanTheUniverse(expected) ? " The universe is only 14 billion years old." : "";
    this.message.replaceChildren("At this pace, it " + verb + " about ", create("strong", "", describeTime(expected)), "." + comparison + " " + advice);
    this.message.hidden = false;
  }
}
