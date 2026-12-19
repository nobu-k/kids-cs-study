/**
 * A line chart of measured times: how the time grows with the size of the input.
 * A table below it contains the same numbers.
 */
import { create, createSvg } from "./dom.js";
import { describeTime, forecast } from "./forecast.js";
import type { Measurements, Series } from "./measurements.js";

const WIDTH = 640;
const HEIGHT = 300;
/** The right margin has room for half of the last label, such as 1,000,000. */
const MARGIN = { top: 12, right: 40, bottom: 44, left: 64 };
/** There are colors for this many series. */
const MAX_SERIES = 3;

/** Round numbers from 0 to at least `max`, about `count` of them. */
export function ticks(max: number, count: number): number[] {
  if (!(max > 0)) {
    return [0, 1];
  }
  const rough = max / count;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((factor) => factor * power).find((candidate) => candidate >= rough) ?? rough;
  const steps = Math.ceil(max / step - 1e-9);
  return Array.from({ length: steps + 1 }, (_, index) => Number((index * step).toPrecision(12)));
}

/** Formats a time in milliseconds with a sensible number of digits. */
export function formatTime(milliseconds: number): string {
  if (milliseconds >= 100 || milliseconds === 0) {
    return milliseconds.toFixed(0);
  }
  return String(Number(milliseconds.toPrecision(2)));
}

export class ChartView {
  private readonly root: HTMLElement;

  constructor(root: HTMLElement) {
    this.root = root;
  }

  clear(): void {
    this.root.hidden = true;
    this.root.replaceChildren();
  }

  show(measurements: Measurements): void {
    const series = measurements.series.slice(0, MAX_SERIES);
    if (series.length === 0) {
      return;
    }
    const tableWasOpen = this.root.querySelector("details")?.open ?? false;
    this.root.hidden = false;
    this.root.replaceChildren(
      create("h4", "", measurements.title),
      create("p", "chart-subtitle", "Time in milliseconds. The lower the line, the faster the code."),
      ...(series.length > 1 ? [legend(series)] : []),
      this.plot(series, measurements.sizeLabel),
      table(series, measurements.sizeLabel, tableWasOpen),
      ...(measurements.isBounded ? [] : outlook(series, measurements.sizeLabel)),
    );
  }

  private plot(series: Series[], sizeLabel: string): HTMLElement {
    const points = series.flatMap((one) => one.points);
    const xTicks = ticks(Math.max(...points.map((point) => point.size)), 6);
    const yTicks = ticks(Math.max(...points.map((point) => point.milliseconds)), 5);
    const xMax = xTicks[xTicks.length - 1] as number;
    const yMax = yTicks[yTicks.length - 1] as number;
    const bottom = HEIGHT - MARGIN.bottom;
    const x = (size: number): number => MARGIN.left + (size / xMax) * (WIDTH - MARGIN.left - MARGIN.right);
    const y = (milliseconds: number): number => bottom - (milliseconds / yMax) * (bottom - MARGIN.top);

    const svg = createSvg("svg", { viewBox: "0 0 " + WIDTH + " " + HEIGHT, role: "img" });
    svg.setAttribute("aria-label", "Line chart. The table below contains the numbers.");
    const text = (content: string, attributes: Record<string, string | number>): SVGTextElement => {
      const element = createSvg("text", attributes);
      element.textContent = content;
      return element;
    };
    for (const tick of yTicks) {
      svg.append(
        createSvg("line", { class: tick === 0 ? "axis" : "gridline", x1: MARGIN.left, x2: WIDTH - MARGIN.right, y1: y(tick), y2: y(tick) }),
        text(tick.toLocaleString("en-US"), { class: "tick", x: MARGIN.left - 8, y: y(tick) + 4, "text-anchor": "end" }),
      );
    }
    for (const tick of xTicks) {
      svg.append(text(tick.toLocaleString("en-US"), { class: "tick", x: x(tick), y: bottom + 18, "text-anchor": "middle" }));
    }
    svg.append(
      text(sizeLabel, { class: "tick", x: (MARGIN.left + WIDTH - MARGIN.right) / 2, y: HEIGHT - 6, "text-anchor": "middle" }),
    );

    const crosshair = createSvg("line", { class: "crosshair", y1: MARGIN.top, y2: bottom, x1: 0, x2: 0 });
    crosshair.style.display = "none";
    svg.append(crosshair);
    series.forEach((one, index) => {
      const path = one.points.map((point, i) => (i === 0 ? "M" : "L") + x(point.size) + " " + y(point.milliseconds));
      svg.append(createSvg("path", { class: "line series-" + (index + 1), d: path.join(" ") }));
      for (const point of one.points) {
        svg.append(createSvg("circle", { class: "marker series-" + (index + 1), cx: x(point.size), cy: y(point.milliseconds), r: 4 }));
      }
    });

    const plot = create("div", "plot");
    const tooltip = create("div", "tooltip");
    tooltip.hidden = true;
    plot.append(svg, tooltip);
    const sizes = [...new Set(points.map((point) => point.size))].sort((a, b) => a - b);
    let selected = -1;
    const select = (index: number): void => {
      selected = index;
      const size = sizes[index];
      if (size === undefined) {
        crosshair.style.display = "none";
        tooltip.hidden = true;
        return;
      }
      crosshair.style.display = "";
      crosshair.setAttribute("x1", String(x(size)));
      crosshair.setAttribute("x2", String(x(size)));
      tooltip.replaceChildren(create("div", "tooltip-title", sizeLabel + " = " + size.toLocaleString("en-US")));
      series.forEach((one, i) => {
        const point = one.points.find((candidate) => candidate.size === size);
        const row = create("div", "tooltip-row");
        row.append(
          create("span", "line-key series-" + (i + 1)),
          create("strong", "", point === undefined ? "–" : formatTime(point.milliseconds) + " ms"),
          create("span", "", one.name),
        );
        tooltip.append(row);
      });
      tooltip.hidden = false;
      const share = x(size) / WIDTH;
      tooltip.style.left = share * 100 + "%";
      tooltip.classList.toggle("left", share > 0.5);
    };
    svg.addEventListener("pointermove", (event) => {
      const box = svg.getBoundingClientRect();
      const position = ((event.clientX - box.left) / box.width) * WIDTH;
      const distance = (size: number): number => Math.abs(x(size) - position);
      select(sizes.reduce((best, size, index) => (distance(size) < distance(sizes[best] as number) ? index : best), 0));
    });
    svg.addEventListener("pointerleave", () => select(-1));
    plot.tabIndex = 0;
    plot.setAttribute("aria-label", "Chart. Use the left and right arrow keys to read the values.");
    plot.addEventListener("keydown", (event) => {
      if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
        event.preventDefault();
        const step = event.key === "ArrowLeft" ? -1 : 1;
        select(Math.min(Math.max(selected + step, 0), sizes.length - 1));
      }
    });
    plot.addEventListener("blur", () => select(-1));
    return plot;
  }
}

function legend(series: Series[]): HTMLElement {
  const element = create("div", "legend");
  series.forEach((one, index) => {
    const entry = create("span", "legend-entry");
    entry.append(create("span", "line-key series-" + (index + 1)), create("span", "", one.name));
    element.append(entry);
  });
  return element;
}

function table(series: Series[], sizeLabel: string, open: boolean): HTMLElement {
  const sizes = [...new Set(series.flatMap((one) => one.points.map((point) => point.size)))].sort((a, b) => a - b);
  const head = create("tr");
  head.append(create("th", "", sizeLabel), ...series.map((one) => create("th", "", one.name)));
  const rows = sizes.map((size) => {
    const row = create("tr");
    row.append(create("td", "", size.toLocaleString("en-US")));
    for (const one of series) {
      const point = one.points.find((candidate) => candidate.size === size);
      row.append(create("td", "", point === undefined ? "–" : formatTime(point.milliseconds) + " ms"));
    }
    return row;
  });
  const element = create("table");
  element.append(head, ...rows);
  const details = create("details");
  details.open = open;
  details.append(create("summary", "", "Show the numbers"), element);
  return details;
}

/** The sizes for which the outlook estimates the times: round numbers, much larger than `size`. */
export function largerSizes(size: number, isExponential: boolean): number[] {
  if (isExponential) {
    return [10, 20, 40].map((more) => size + more);
  }
  const first = 10 ** Math.ceil(Math.log10(5 * size));
  return [first, 10 * first, 100 * first];
}

/** Says how long it would take for much larger inputs. Nothing if there are too few points. */
function outlook(series: Series[], sizeLabel: string): HTMLElement[] {
  if (series.some((one) => one.points.length < 3)) {
    return [];
  }
  const largest = Math.max(...series.flatMap((one) => one.points.map((point) => point.size)));
  const isExponential = series.some((one) => forecast(one.points, largest)?.isExponential);
  const head = create("tr");
  head.append(create("th", "", sizeLabel), ...series.map((one) => create("th", "", one.name)));
  const rows = largerSizes(largest, isExponential).map((size) => {
    const row = create("tr");
    row.append(
      create("td", "", size.toLocaleString("en-US")),
      ...series.map((one) => create("td", "", describeTime(forecast(one.points, size)?.milliseconds ?? 0))),
    );
    return row;
  });
  const element = create("table", "outlook");
  element.append(head, ...rows);
  return [create("p", "outlook-title", "And with more data? If the time goes on growing like this, it takes about:"), element];
}
