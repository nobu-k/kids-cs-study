/**
 * Reads the measurements that a program prints (see //content/harness:measure.py):
 *
 *   @chart <title> <what the size is>
 *   @point <series> <size> <milliseconds>
 *   @bounded                                  if there are no much larger sizes
 *
 * The parts are separated by tabs. All other lines are normal output.
 */
import type { OutputSink, OutputStream } from "./runner.js";

export interface Point {
  size: number;
  milliseconds: number;
}

export interface Series {
  name: string;
  points: Point[];
}

export interface Measurements {
  title: string;
  sizeLabel: string;
  /** Whether there are no much larger inputs, e.g. because a board has a fixed size. */
  isBounded: boolean;
  series: Series[];
}

/** Passes normal output on to another sink and collects the measurements. */
export class MeasurementSink implements OutputSink {
  readonly measurements: Measurements = { title: "", sizeLabel: "", isBounded: false, series: [] };
  private readonly output: OutputSink;
  private readonly onChange: () => void;
  /** The beginning of a line of standard output whose end is still missing. */
  private rest = "";

  constructor(output: OutputSink, onChange: () => void) {
    this.output = output;
    this.onChange = onChange;
  }

  write(stream: OutputStream, text: string): void {
    if (stream !== "stdout") {
      this.output.write(stream, text);
      return;
    }
    const lines = (this.rest + text).split("\n");
    this.rest = lines.pop() ?? "";
    for (const line of lines) {
      this.readLine(line);
    }
  }

  wait(text: string): void {
    this.output.wait(text);
  }

  /** Handles a last line without a line break. */
  finish(): void {
    if (this.rest !== "") {
      this.output.write("stdout", this.rest);
      this.rest = "";
    }
  }

  private readLine(line: string): void {
    const [command, ...values] = line.split("\t");
    if (command === "@chart" && values.length === 2) {
      this.measurements.title = values[0] ?? "";
      this.measurements.sizeLabel = values[1] ?? "";
    } else if (command === "@bounded") {
      this.measurements.isBounded = true;
    } else if (command === "@point" && values.length === 3) {
      const name = values[0] ?? "";
      let series = this.measurements.series.find((known) => known.name === name);
      if (series === undefined) {
        series = { name, points: [] };
        this.measurements.series.push(series);
      }
      series.points.push({ size: Number(values[1]), milliseconds: Number(values[2]) });
    } else {
      this.output.write("stdout", line + "\n");
      return;
    }
    this.onChange();
  }
}
