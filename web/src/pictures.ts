/**
 * Shows the pictures that a program draws (see show_picture in //content/harness). Each
 * picture is a line of the output:
 *
 *   @picture <caption> <rows, separated by slashes>
 *
 * The parts are separated by tabs. Each character of a row is a colored cell. Several
 * pictures are the steps of an animation.
 */
import { StepControls } from "./animation/controls.js";
import { create, createSvg } from "./dom.js";

/** The characters that have a color. "0" is black and "9" is white. All others are empty. */
const COLORS = "0123456789#rgbyopcm";

/** Pictures follow each other faster than the steps of an explanation. */
const SPEEDS = [
  ["slow", 800, 0],
  ["normal", 250, 0],
  ["fast", 70, 0],
] as const;

/** The largest size of a picture, in pixels. */
const MAX_WIDTH = 480;
const MAX_HEIGHT = 560;

interface DrawnPicture {
  caption: string;
  rows: string[];
}

export class PicturesView {
  readonly element = create("div", "pictures");
  private readonly pictures: DrawnPicture[] = [];
  private readonly svg = createSvg("svg", { role: "img", "shape-rendering": "crispEdges" });
  private readonly caption = create("p", "animation-caption");
  private readonly controls = new StepControls("your pictures", (index) => this.draw(index), SPEEDS);

  constructor() {
    this.controls.element.hidden = true;
    this.element.append(this.svg, this.caption, this.controls.element);
  }

  add(caption: string, picture: string): void {
    this.pictures.push({ caption, rows: picture.split("/") });
    if (this.pictures.length === 1) {
      this.draw(0);
    }
  }

  /** Is called when there are no more pictures. */
  finish(): void {
    if (this.pictures.length > 1) {
      this.controls.element.hidden = false;
      this.controls.load(this.pictures.length);
      if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
        this.controls.play();
      }
    }
  }

  /** Is called when the view is not needed anymore. */
  stop(): void {
    this.controls.pause();
  }

  private draw(index: number): void {
    const picture = this.pictures[index];
    if (picture === undefined) {
      return;
    }
    const width = Math.max(1, ...picture.rows.map((row) => row.length));
    const height = picture.rows.length;
    // One path for each color, with a rectangle for neighbors that have the same color.
    const paths = new Map<string, string>();
    picture.rows.forEach((row, y) => {
      for (let x = 0; x < row.length; ) {
        const color = row[x] as string;
        let end = x + 1;
        while (row[end] === color) {
          end += 1;
        }
        if (COLORS.includes(color)) {
          paths.set(color, (paths.get(color) ?? "") + "M" + x + " " + y + "h" + (end - x) + "v1h" + (x - end) + "z");
        }
        x = end;
      }
    });
    this.svg.setAttribute("viewBox", "0 0 " + width + " " + height);
    this.svg.setAttribute("aria-label", picture.caption);
    // Small pictures get large cells, but no picture fills the whole page.
    this.svg.style.width = Math.min(width * Math.min(24, MAX_HEIGHT / height), MAX_WIDTH) + "px";
    this.svg.replaceChildren(...[...paths].map(([color, d]) => createSvg("path", { class: "cell-" + (color === "#" ? "ink" : color), d })));
    this.caption.textContent = picture.caption;
  }
}
