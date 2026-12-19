/** Plays an animation (see scene.ts) as an SVG picture whose shapes move. */
import { create, createSvg } from "../dom.js";
import {
  bounds,
  heightOf,
  parseNumbers,
  randomNumbers,
  widthOf,
  type Animation,
  type Frame,
  type Link,
  type Shape,
} from "./scene.js";

/** How many milliseconds each step takes, and how many of them the shapes move. */
const SPEEDS: ReadonlyArray<readonly [name: string, step: number, move: number]> = [
  ["slow", 2600, 900],
  ["normal", 1500, 550],
  ["fast", 600, 300],
];

interface DrawnShape {
  shape: Shape;
  group: SVGGElement;
  /** The current place and opacity, and those at the beginning of the movement. */
  x: number;
  y: number;
  opacity: number;
  start: { x: number; y: number; opacity: number };
  /** Whether the shape is in the current frame. Otherwise, it is disappearing. */
  present: boolean;
}

interface DrawnLink {
  link: Link;
  line: SVGLineElement;
  text: SVGTextElement;
}

export class AnimationPlayer {
  private readonly root: HTMLElement;
  private readonly svg = createSvg("svg", { role: "img" });
  private readonly linkLayer = createSvg("g");
  private readonly slotLayer = createSvg("g");
  private readonly shapeLayer = createSvg("g");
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
  private request = 0;
  private readonly shapes = new Map<string, DrawnShape>();
  private readonly links = new Map<string, DrawnLink>();

  constructor(root: HTMLElement) {
    this.root = root;
    this.build();
  }

  private build(): void {
    const marker = createSvg("marker", {
      id: "arrow",
      viewBox: "0 0 10 10",
      refX: 9,
      refY: 5,
      markerWidth: 7,
      markerHeight: 7,
      orient: "auto-start-reverse",
    });
    marker.append(createSvg("path", { d: "M 0 1 L 9 5 L 0 9 z", class: "arrowhead" }));
    const defs = createSvg("defs");
    defs.append(marker);
    this.svg.append(defs, this.slotLayer, this.linkLayer, this.shapeLayer);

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
    picture.append(this.svg);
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
    for (const layer of [this.slotLayer, this.linkLayer, this.shapeLayer]) {
      layer.replaceChildren();
    }
    this.shapes.clear();
    this.links.clear();
    const box = bounds(frames);
    this.svg.setAttribute("viewBox", [box.x, box.y, box.width, box.height].join(" "));
    // Do not enlarge small pictures.
    this.svg.style.maxWidth = box.width * 1.15 + "px";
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
    this.svg.setAttribute("aria-label", frame.caption);
    this.updateControls();

    for (const drawn of this.shapes.values()) {
      drawn.present = false;
    }
    for (const shape of frame.shapes) {
      this.updateShape(shape);
    }
    for (const drawn of this.shapes.values()) {
      drawn.start = { x: drawn.x, y: drawn.y, opacity: drawn.opacity };
    }
    this.updateLinks(frame.links);

    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const duration = move && !reduced ? this.currentSpeed()[2] : 0;
    const started = performance.now();
    window.cancelAnimationFrame(this.request);
    const draw = (now: number): void => {
      const time = duration === 0 ? 1 : Math.min(Math.max((now - started) / duration, 0), 1);
      // Start and stop gently.
      this.draw(time * time * (3 - 2 * time));
      if (time < 1) {
        this.request = window.requestAnimationFrame(draw);
      }
    };
    draw(started);
  }

  private updateShape(shape: Shape): void {
    let drawn = this.shapes.get(shape.id);
    if (drawn === undefined || drawn.shape.kind !== shape.kind) {
      drawn?.group.remove();
      const group = createSvg("g");
      (shape.kind === "slot" ? this.slotLayer : this.shapeLayer).append(group);
      const start = { x: shape.x, y: shape.y, opacity: 0 };
      drawn = { shape, group, ...start, start, present: true };
      this.shapes.set(shape.id, drawn);
    }
    drawn.shape = shape;
    drawn.present = true;

    const width = widthOf(shape);
    const height = heightOf(shape);
    drawn.group.setAttribute("class", "shape " + shape.kind + (shape.state === undefined ? "" : " " + shape.state));
    const children: SVGElement[] = [];
    if (shape.kind === "circle" && width === height) {
      children.push(createSvg("circle", { r: width / 2 }));
    } else if (shape.kind !== "text") {
      children.push(createSvg("rect", { x: -width / 2, y: -height / 2, width, height, rx: shape.kind === "circle" ? height / 2 : 4 }));
    }
    const text = createSvg("text", { "text-anchor": "middle", "dominant-baseline": "central" });
    text.textContent = shape.text;
    if (shape.kind !== "text" && shape.text.length * 9 > width) {
      // Make long texts fit.
      text.setAttribute("textLength", String(width - 6));
      text.setAttribute("lengthAdjust", "spacingAndGlyphs");
    }
    children.push(text);
    if (shape.note !== undefined) {
      const y = shape.noteAbove ? -height / 2 - 7 : height / 2 + 12;
      const note = createSvg("text", { class: "note", "text-anchor": "middle", y });
      note.textContent = shape.note;
      children.push(note);
    }
    drawn.group.replaceChildren(...children);
  }

  private updateLinks(links: Link[]): void {
    const ids = new Set(links.map((link) => link.id));
    for (const [id, drawn] of this.links) {
      if (!ids.has(id)) {
        drawn.line.remove();
        drawn.text.remove();
        this.links.delete(id);
      }
    }
    for (const link of links) {
      let drawn = this.links.get(link.id);
      if (drawn === undefined) {
        drawn = {
          link,
          line: createSvg("line"),
          text: createSvg("text", { class: "link-text", "text-anchor": "middle", "dominant-baseline": "central" }),
        };
        this.linkLayer.append(drawn.line, drawn.text);
        this.links.set(link.id, drawn);
      }
      drawn.link = link;
      drawn.line.setAttribute("class", "link" + (link.state === undefined ? "" : " " + link.state));
      if (link.arrow) {
        drawn.line.setAttribute("marker-end", "url(#arrow)");
      } else {
        drawn.line.removeAttribute("marker-end");
      }
      drawn.text.textContent = link.text ?? "";
    }
  }

  /** Draws the movement. `share` goes from 0 (the beginning) to 1 (the end). */
  private draw(share: number): void {
    for (const [id, drawn] of this.shapes) {
      const { shape, start } = drawn;
      if (drawn.present) {
        drawn.x = start.x + (shape.x - start.x) * share;
        drawn.y = start.y + (shape.y - start.y) * share;
        drawn.opacity = start.opacity + (1 - start.opacity) * share;
      } else {
        drawn.opacity = start.opacity * (1 - share);
        if (share === 1) {
          drawn.group.remove();
          this.shapes.delete(id);
          continue;
        }
      }
      drawn.group.setAttribute("transform", "translate(" + drawn.x + " " + drawn.y + ")");
      drawn.group.setAttribute("opacity", String(drawn.opacity));
    }
    for (const { link, line, text } of this.links.values()) {
      const from = this.shapes.get(link.from);
      const to = this.shapes.get(link.to);
      if (from === undefined || to === undefined) {
        continue;
      }
      const [x1, y1] = borderPoint(from, to);
      const [x2, y2] = borderPoint(to, from);
      for (const [name, value] of Object.entries({ x1, y1, x2, y2 })) {
        line.setAttribute(name, String(value));
      }
      const opacity = String(Math.min(from.opacity, to.opacity));
      line.setAttribute("opacity", opacity);
      text.setAttribute("opacity", opacity);
      // Beside the middle of the line.
      const length = Math.hypot(x2 - x1, y2 - y1) || 1;
      text.setAttribute("x", String((x1 + x2) / 2 + ((y2 - y1) / length) * 11));
      text.setAttribute("y", String((y1 + y2) / 2 - ((x2 - x1) / length) * 11));
    }
  }
}

/** The point where a line from the center of `shape` to `other` leaves the shape. */
function borderPoint(shape: DrawnShape, other: DrawnShape): [number, number] {
  const dx = other.x - shape.x;
  const dy = other.y - shape.y;
  const width = widthOf(shape.shape);
  const height = heightOf(shape.shape);
  if (dx === 0 && dy === 0) {
    return [shape.x, shape.y];
  }
  const share =
    shape.shape.kind === "circle"
      ? width / 2 / Math.hypot(dx, dy)
      : Math.min(width / 2 / Math.abs(dx || 1e-9), height / 2 / Math.abs(dy || 1e-9));
  return [shape.x + dx * Math.min(share, 1), shape.y + dy * Math.min(share, 1)];
}
