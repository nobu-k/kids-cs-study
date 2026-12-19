/** Draws frames (see scene.ts) as an SVG picture, and moves the shapes between them. */
import { createSvg } from "../dom.js";
import { bounds, heightOf, widthOf, type Frame, type Link, type Shape } from "./scene.js";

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

/** Wide pictures can be scrolled instead of being too small to read. */
const MIN_SCALE = 0.7;

/** The arrowheads of each picture need an id of their own. */
let pictures = 0;

export class Picture {
  readonly element = createSvg("svg", { role: "img" });
  private readonly linkLayer = createSvg("g");
  private readonly slotLayer = createSvg("g");
  private readonly shapeLayer = createSvg("g");
  private readonly arrowId: string;
  private request = 0;
  /** The part of the plane that is visible, from the left to the right. */
  private range = { left: 0, width: 1 };
  private readonly shapes = new Map<string, DrawnShape>();
  private readonly links = new Map<string, DrawnLink>();

  constructor() {
    pictures += 1;
    this.arrowId = "arrow" + pictures;
    const marker = createSvg("marker", {
      id: this.arrowId,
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
    this.element.append(defs, this.slotLayer, this.linkLayer, this.shapeLayer);
  }

  /** Removes everything, and makes room for what `frames` show. */
  prepare(frames: Frame[]): void {
    window.cancelAnimationFrame(this.request);
    for (const layer of [this.slotLayer, this.linkLayer, this.shapeLayer]) {
      layer.replaceChildren();
    }
    this.shapes.clear();
    this.links.clear();
    const box = bounds(frames);
    this.range = { left: box.x, width: box.width };
    this.element.setAttribute("viewBox", [box.x, box.y, box.width, box.height].join(" "));
    // Do not enlarge small pictures.
    this.element.style.maxWidth = box.width * 1.15 + "px";
    this.element.style.minWidth = box.width * MIN_SCALE + "px";
    this.element.parentElement?.scrollTo?.({ left: 0 });
  }

  /** Shows a frame. The shapes need `duration` milliseconds to move to their new places. */
  show(frame: Frame, duration = 0): void {
    this.element.setAttribute("aria-label", frame.caption);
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
    const moving = reduced ? 0 : duration;
    this.follow(frame, moving > 0);
    const started = performance.now();
    window.cancelAnimationFrame(this.request);
    const draw = (now: number): void => {
      const time = moving === 0 ? 1 : Math.min(Math.max((now - started) / moving, 0), 1);
      // Start and stop gently.
      this.draw(time * time * (3 - 2 * time));
      if (time < 1) {
        this.request = window.requestAnimationFrame(draw);
      }
    };
    draw(started);
  }

  /** Scrolls to what a frame is about, if the picture is wider than its parent. */
  private follow(frame: Frame, smooth: boolean): void {
    const parent = this.element.parentElement;
    if (parent === null || parent.scrollWidth <= parent.clientWidth) {
      return;
    }
    const withState = (...states: string[]): number[] =>
      frame.shapes.filter((shape) => shape.state !== undefined && states.includes(shape.state)).map((shape) => shape.x);
    const places = [withState("focus"), withState("compare", "wrong"), withState("done")].find((found) => found.length > 0);
    if (places === undefined) {
      return;
    }
    const middle = (Math.min(...places) + Math.max(...places)) / 2;
    const scale = this.element.getBoundingClientRect().width / this.range.width;
    parent.scrollTo({ left: (middle - this.range.left) * scale - parent.clientWidth / 2, behavior: smooth ? "smooth" : "auto" });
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
      const anchor = shape.noteBeside ? "start" : "middle";
      const note = createSvg("text", { class: "note", "text-anchor": anchor, x: 0, y });
      if (shape.noteBeside) {
        note.setAttribute("x", String(width / 2 + 4));
        note.setAttribute("y", "4");
      }
      note.textContent = shape.note;
      children.push(note);
    }
    if (shape.tag !== undefined) {
      const tag = createSvg("text", { class: "tag", "text-anchor": "middle", y: -height / 2 - 7 });
      tag.textContent = shape.tag;
      children.push(tag);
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
        drawn.line.setAttribute("marker-end", "url(#" + this.arrowId + ")");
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
      let [x1, y1] = borderPoint(from, to);
      let [x2, y2] = borderPoint(to, from);
      if (link.shift !== undefined) {
        const distance = Math.hypot(x2 - x1, y2 - y1) || 1;
        const [dx, dy] = [(-(y2 - y1) / distance) * link.shift, ((x2 - x1) / distance) * link.shift];
        [x1, y1, x2, y2] = [x1 + dx, y1 + dy, x2 + dx, y2 + dy];
      }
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
