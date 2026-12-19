/** Plays an animation (see scene.ts). */
import { create } from "../dom.js";
import { StepControls } from "./controls.js";
import { Picture } from "./picture.js";
import { parseNumbers, randomNumbers, type Animation, type Frame } from "./scene.js";

export class AnimationPlayer {
  private readonly root: HTMLElement;
  private readonly picture = new Picture();
  private readonly controls = new StepControls("the animation", (index, duration) => this.showFrame(index, duration));
  private readonly title = create("h3");
  private readonly caption = create("p", "animation-caption");
  private readonly form = create("form", "animation-numbers");
  private readonly numbersLabel = create("span");
  private readonly numbers = create("input");
  private readonly message = create("span", "animation-message");

  private animation: Animation | null = null;
  private frames: Frame[] = [];

  constructor(root: HTMLElement) {
    this.root = root;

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
    this.root.replaceChildren(this.title, picture, this.caption, this.controls.element, this.form);
  }

  /** Shows the beginning of `animation`, or nothing. */
  show(animation: Animation | null): void {
    this.controls.pause();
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
    this.controls.play();
  }

  private load(frames: Frame[]): void {
    this.frames = frames;
    this.picture.prepare(frames);
    this.controls.load(frames.length);
  }

  private showFrame(index: number, duration: number): void {
    const frame = this.frames[index] as Frame;
    this.caption.textContent = frame.caption;
    this.picture.show(frame, duration);
  }
}
