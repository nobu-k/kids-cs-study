/** Buttons and a slider to move through a number of steps. */
import { create } from "../dom.js";

/** How many milliseconds each step takes, and how many of them the shapes move. */
type Speed = readonly [name: string, step: number, move: number];

const SPEEDS: readonly Speed[] = [
  ["slow", 2600, 900],
  ["normal", 1500, 550],
  ["fast", 600, 300],
];

export class StepControls {
  readonly element = create("div", "step-controls");
  private readonly counter = create("span", "step-counter");
  private readonly slider = create("input");
  private readonly playButton = create("button", "primary");
  private readonly backButton = create("button", "", "◀ Step");
  private readonly forwardButton = create("button", "", "Step ▶");
  private readonly speed = create("select");
  private readonly onStep: (index: number, duration: number) => void;
  private readonly speeds: readonly Speed[];
  private count = 1;
  private index = 0;
  private playing = false;
  private timer = 0;

  /**
   * `onStep` is called when another step has to be shown, with the time that shapes
   * may need to move to their new places. `name` describes the steps.
   */
  constructor(name: string, onStep: (index: number, duration: number) => void, speeds = SPEEDS) {
    this.onStep = onStep;
    this.speeds = speeds;
    this.slider.type = "range";
    this.slider.min = "0";
    this.slider.setAttribute("aria-label", "Step of " + name);
    this.slider.addEventListener("input", () => {
      // pause() moves the slider back to the current step, so read it before.
      const index = Number(this.slider.value);
      this.pause();
      this.goTo(index, false);
    });
    for (const button of [this.playButton, this.backButton, this.forwardButton]) {
      button.type = "button";
    }
    this.playButton.addEventListener("click", () => (this.playing ? this.pause() : this.play()));
    this.backButton.addEventListener("click", () => {
      this.pause();
      this.goTo(this.index - 1, true);
    });
    this.forwardButton.addEventListener("click", () => {
      this.pause();
      this.goTo(this.index + 1, true);
    });
    this.speed.append(
      ...speeds.map(([speed]) => {
        const option = create("option", "", speed);
        option.value = speed;
        return option;
      }),
    );
    this.speed.value = "normal";
    this.speed.setAttribute("aria-label", "Speed of " + name);
    this.element.append(this.playButton, this.backButton, this.forwardButton, this.slider, this.counter, this.speed);
  }

  /** Begins again, with another number of steps. */
  load(count: number): void {
    this.pause();
    this.count = count;
    this.slider.max = String(count - 1);
    this.goTo(0, false);
  }

  play(): void {
    if (this.index === this.count - 1) {
      this.goTo(0, false);
    }
    this.playing = true;
    this.update();
    this.scheduleNext();
  }

  pause(): void {
    this.playing = false;
    window.clearTimeout(this.timer);
    this.update();
  }

  /** Lets the user go on with the keyboard. */
  focus(): void {
    this.forwardButton.focus({ preventScroll: true });
  }

  private scheduleNext(): void {
    window.clearTimeout(this.timer);
    this.timer = window.setTimeout(() => {
      this.goTo(this.index + 1, true);
      if (this.index === this.count - 1) {
        this.pause();
      } else {
        this.scheduleNext();
      }
    }, this.currentSpeed()[1]);
  }

  private currentSpeed(): Speed {
    return this.speeds.find(([name]) => name === this.speed.value) ?? (this.speeds[0] as Speed);
  }

  private update(): void {
    const isLast = this.index >= this.count - 1;
    this.playButton.textContent = this.playing ? "Pause" : this.index > 0 && isLast ? "Play again" : "Play";
    this.backButton.disabled = this.index === 0;
    this.forwardButton.disabled = isLast;
    this.slider.value = String(this.index);
    this.counter.textContent = this.index + 1 + " / " + this.count;
  }

  /** Shows another step. If `move` is set, the shapes move to their new places. */
  private goTo(index: number, move: boolean): void {
    this.index = Math.min(Math.max(index, 0), this.count - 1);
    this.update();
    this.onStep(this.index, move ? this.currentSpeed()[2] : 0);
  }
}
