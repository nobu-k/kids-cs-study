/** Plays an animation (see scene.ts). */
import { create } from "../dom.js";
import { Picture } from "./picture.js";
import { parseNumbers, randomNumbers, type Animation, type Frame } from "./scene.js";

/** How many milliseconds each step takes, and how many of them the shapes move. */
const SPEEDS: ReadonlyArray<readonly [name: string, step: number, move: number]> = [
  ["slow", 2600, 900],
  ["normal", 1500, 550],
  ["fast", 600, 300],
];

export class AnimationPlayer {
  private readonly root: HTMLElement;
  private readonly picture = new Picture();
  private readonly title = create("h3");
  private readonly caption = create("p", "animation-caption");
  private readonly counter = create("span", "animation-counter");
  private readonly slider = create("input");
  private readonly playButton = create("button", "primary");
  private readonly backButton = create("button", "", "◀ Step");
  private readonly forwardButton = create("button", "", "Step ▶");
  private readonly speed = create("select");
  private readonly form = create("form", "animation-numbers");
  private readonly numbersLabel = create("span");
  private readonly numbers = create("input");
  private readonly message = create("span", "animation-message");

  private animation: Animation | null = null;
  private frames: Frame[] = [];
  private index = 0;
  private playing = false;
  private timer = 0;

  constructor(root: HTMLElement) {
    this.root = root;
    this.build();
  }

  private build(): void {
    this.slider.type = "range";
    this.slider.min = "0";
    this.slider.setAttribute("aria-label", "Step of the animation");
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
      ...SPEEDS.map(([name]) => {
        const option = create("option", "", name);
        option.value = name;
        return option;
      }),
    );
    this.speed.value = "normal";
    this.speed.setAttribute("aria-label", "Speed of the animation");
    const controls = create("div", "animation-controls");
    controls.append(this.playButton, this.backButton, this.forwardButton, this.slider, this.counter, this.speed);

    this.numbers.type = "text";
    this.numbers.autocomplete = "off";
    const useButton = create("button", "", "Use");
    useButton.type = "submit";
    const randomButton = create("button", "", "Random");
    randomButton.type = "button";
    randomButton.addEventListener("click", () => {
      if (this.animation?.numbers !== undefined) {
        this.numbers.value = randomNumbers(this.animation.numbers).join(" ");
        this.useNumbers();
      }
    });
    this.form.addEventListener("submit", (event) => {
      event.preventDefault();
      this.useNumbers();
    });
    const label = create("label");
    label.append(this.numbersLabel, this.numbers);
    this.message.setAttribute("role", "status");
    this.form.append(label, useButton, randomButton, this.message);

    const picture = create("div", "animation-picture");
    picture.append(this.picture.element);
    this.caption.setAttribute("aria-live", "polite");
    this.root.replaceChildren(this.title, picture, this.caption, controls, this.form);
  }

  /** Shows the beginning of `animation`, or nothing. */
  show(animation: Animation | null): void {
    this.pause();
    this.animation = animation;
    this.root.hidden = animation === null;
    if (animation === null) {
      return;
    }
    this.title.textContent = animation.title;
    this.form.hidden = animation.numbers === undefined;
    if (animation.numbers !== undefined) {
      this.numbersLabel.textContent = animation.numbers.label;
      this.numbers.value = animation.numbers.initial.join(" ");
    }
    this.message.textContent = "";
    this.load(animation.frames(animation.numbers?.initial ?? []));
  }

  private useNumbers(): void {
    const input = this.animation?.numbers;
    if (this.animation === null || input === undefined) {
      return;
    }
    const numbers = parseNumbers(this.numbers.value, input);
    if (typeof numbers === "string") {
      this.message.textContent = numbers;
      return;
    }
    this.message.textContent = "";
    this.load(this.animation.frames(numbers));
    this.play();
  }

  private load(frames: Frame[]): void {
    this.pause();
    this.frames = frames;
    this.picture.prepare(frames);
    this.slider.max = String(frames.length - 1);
    this.goTo(0, false);
  }

  private play(): void {
    if (this.index === this.frames.length - 1) {
      this.goTo(0, false);
    }
    this.playing = true;
    this.updateControls();
    this.scheduleNext();
  }

  private pause(): void {
    this.playing = false;
    window.clearTimeout(this.timer);
    this.updateControls();
  }

  private scheduleNext(): void {
    window.clearTimeout(this.timer);
    this.timer = window.setTimeout(() => {
      this.goTo(this.index + 1, true);
      if (this.index === this.frames.length - 1) {
        this.pause();
      } else {
        this.scheduleNext();
      }
    }, this.currentSpeed()[1]);
  }

  private currentSpeed(): readonly [string, number, number] {
    return SPEEDS.find(([name]) => name === this.speed.value) ?? (SPEEDS[1] as readonly [string, number, number]);
  }

  private updateControls(): void {
    this.playButton.textContent = this.playing ? "Pause" : this.index > 0 && this.index === this.frames.length - 1 ? "Play again" : "Play";
    this.backButton.disabled = this.index === 0;
    this.forwardButton.disabled = this.index >= this.frames.length - 1;
    this.slider.value = String(this.index);
    this.counter.textContent = this.index + 1 + " / " + this.frames.length;
  }

  /** Shows another frame. If `move` is set, the shapes move to their new places. */
  private goTo(index: number, move: boolean): void {
    this.index = Math.min(Math.max(index, 0), this.frames.length - 1);
    const frame = this.frames[this.index] as Frame;
    this.caption.textContent = frame.caption;
    this.updateControls();
    this.picture.show(frame, move ? this.currentSpeed()[2] : 0);
  }
}
