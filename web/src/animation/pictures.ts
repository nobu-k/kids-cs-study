/** Animations for the topics "Computer graphics" and "Machine learning". */
import { label } from "./layout.js";
import { Recorder, type Animation, type Link, type Shape, type State } from "./scene.js";

const CELL = 36;

/** A grid of cells. */
function cells(width: number, height: number, stateOf: (x: number, y: number) => State | undefined, textOf: (x: number, y: number) => string = () => ""): Shape[] {
  return Array.from({ length: width * height }, (_, index): Shape => {
    const [x, y] = [index % width, Math.floor(index / width)];
    return { id: "cell" + x + "-" + y, kind: "box", x: x * CELL, y: y * CELL, width: CELL - 3, height: CELL - 3, text: textOf(x, y), state: stateOf(x, y) };
  });
}

const dot = (id: string, x: number, y: number, text = "", state?: State, size = 22): Shape => ({ id, kind: "circle", x, y, width: size, height: size, text, state });

const rectangle: Animation = {
  title: "Row by row, column by column",
  frames() {
    const scene = new Recorder();
    const [left, top, width, height] = [1, 1, 3, 2];
    const done = new Set<string>();
    const show = (caption: string, current = ""): void =>
      scene.step(caption, [
        ...cells(6, 4, (x, y) => (x + "-" + y === current ? "focus" : done.has(x + "-" + y) ? "done" : undefined)),
        ...[0, 1, 2, 3, 4, 5].map((x) => label("column" + x, String(x), x * CELL, -32)),
        ...[0, 1, 2, 3].map((y) => label("row" + y, String(y), -32, y * CELL)),
      ]);
    show("fill_rectangle with left = 1, top = 1, width = 3 and height = 2.");
    for (let y = top; y < top + height; y += 1) {
      for (let x = left; x < left + width; x += 1) {
        show("Color the cell in row y = " + y + " and column x = " + x + ".", x + "-" + y);
        done.add(x + "-" + y);
      }
    }
    show("The rectangle is complete.");
    return scene.frames;
  },
};

const line: Animation = {
  title: "Take equal steps, and round",
  numbers: { label: "End of the line: x (1 to 12) and y (0 to 7)", initial: [8, 3], count: [2, 2] },
  frames([first = 1, second = 0]) {
    const scene = new Recorder();
    const [endX, endY] = [Math.min(Math.max(first, 1), 12), Math.min(Math.max(second, 0), 7)];
    const steps = Math.max(endX, endY);
    const done = new Set<string>();
    const show = (caption: string, x = -1, y = -1): void => {
      const current = Math.round(x) + "-" + Math.round(y);
      scene.step(caption, [
        ...cells(endX + 1, endY + 1, (column, row_) => (column + "-" + row_ === current ? "focus" : done.has(column + "-" + row_) ? "done" : undefined)),
        ...(x < 0 ? [] : [dot("exact", x * CELL, y * CELL, "", "compare", 10)]),
      ]);
    };
    show("A line from (0, 0) to (" + endX + ", " + endY + "). The larger distance is " + steps + ", so take " + steps + " steps.");
    for (let step = 0; step <= steps; step += 1) {
      const [x, y] = [(endX * step) / steps, (endY * step) / steps];
      show("The exact position is (" + Number(x.toFixed(2)) + ", " + Number(y.toFixed(2)) + "). The closest cell is (" + Math.round(x) + ", " + Math.round(y) + ").", x, y);
      done.add(Math.round(x) + "-" + Math.round(y));
    }
    show("The line is complete, without any gaps.");
    return scene.frames;
  },
};

const fill: Animation = {
  title: "The stack of places to visit",
  frames() {
    const scene = new Recorder();
    const picture = ["..#.", ".#..", "#..."];
    const painted = new Set<string>();
    const stack = ["0-0"];
    const show = (caption: string, current = "", state: State = "focus"): void =>
      scene.step(caption, [
        ...cells(
          4,
          3,
          (x, y) => (x + "-" + y === current ? state : painted.has(x + "-" + y) ? "done" : undefined),
          (x, y) => (picture[y]?.[x] === "#" ? "#" : ""),
        ),
        label("stack", "stack: " + (stack.length === 0 ? "empty" : stack.map((one) => "(" + one.replace(/(\d)-(\d)/, "$1, $2") + ")").slice(-4).join(" ")), 270, 36),
      ]);
    show("The bucket is poured at the top left.");
    while (stack.length > 0) {
      const place = stack.pop() as string;
      const [x, y] = [Number(place[0]), Number(place[2])];
      if (painted.has(place)) {
        show("This cell is painted already. Skip it.", place, "compare");
        continue;
      }
      if (picture[y]?.[x] === "#") {
        show("This cell has another color. It is the border.", place, "wrong");
        continue;
      }
      painted.add(place);
      const neighbors = [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]].filter(([a = 0, b = 0]) => a >= 0 && b >= 0 && a < 4 && b < 3);
      stack.push(...neighbors.map(([a, b]) => a + "-" + b));
      show("Paint it, and put its neighbors on the stack.", place);
    }
    show("The stack is empty. The right side was not reached.");
    return scene.frames;
  },
};

const rotate: Animation = {
  title: "A triangle turns around the middle",
  numbers: { label: "Degrees for each step", initial: [30], count: [1, 1] },
  frames([degrees = 0]) {
    const scene = new Recorder();
    const corners = [[0, -110], [50, 50], [-50, 50]] as const;
    const step = ((degrees % 360) + 360) % 360;
    for (let turn = 0; turn <= 12; turn += 1) {
      const angle = (step * turn * Math.PI) / 180;
      const places = corners.map(([x, y]) => [x * Math.cos(angle) - y * Math.sin(angle), x * Math.sin(angle) + y * Math.cos(angle)] as const);
      const [x, y] = places[0] as readonly [number, number];
      scene.step(
        turn === 0 ? "The corner A is at (0, -110)." : "After " + step * turn + " degrees, A is at (" + Math.round(x) + ", " + Math.round(y) + ").",
        [
          dot("edge1", -150, -120, "", undefined, 1),
          dot("edge2", 150, 120, "", undefined, 1),
          dot("middle", 0, 0, "", "muted", 8),
          ...places.map(([px, py], index) => dot("corner" + index, px, py, "ABC"[index], index === 0 ? "focus" : undefined, 30)),
        ],
        [0, 1, 2].map((index) => ({ id: "side" + index, from: "corner" + index, to: "corner" + ((index + 1) % 3) })),
      );
    }
    return scene.frames;
  },
};

const project: Animation = {
  title: "The same post, farther and farther away",
  frames() {
    const scene = new Recorder();
    const [eye, screen, height] = [0, 100, 120];
    for (const distance of [150, 200, 300, 400, 600]) {
      const size = (height * screen) / distance;
      scene.step(
        "The post is at the distance " + distance + ". On the screen, it is " + height + " · " + screen + " / " + distance + " = " + Math.round(size) + " high.",
        [
          dot("eye", eye, 0, "", "focus", 18),
          label("eye-name", "eye", eye, 28),
          { id: "screen", kind: "box", x: screen, y: -55, width: 4, height: 130, text: "" },
          label("screen-name", "screen", screen, 28),
          { id: "post", kind: "box", x: distance, y: -height / 2, width: 12, height, text: "", state: "done" },
          dot("top", distance, -height, "", undefined, 4),
          dot("image", screen, -size, "", "compare", 12),
          dot("far", 640, 0, "", undefined, 1),
        ],
        [
          { id: "ray", from: "eye", to: "top", state: "focus" },
          { id: "ground", from: "eye", to: "far", state: "muted" },
        ],
      );
    }
    return scene.frames;
  },
};

const ray: Animation = {
  title: "What does the eye see?",
  frames() {
    const scene = new Recorder();
    const [centerX, centerY, radius] = [300, 20, 80];
    for (const slope of [-0.5, -0.3, -0.15, 0, 0.15, 0.3, 0.5]) {
      const length = Math.hypot(1, slope);
      const [dx, dy] = [1 / length, slope / length];
      const b = dx * centerX + dy * centerY;
      const c = centerX ** 2 + centerY ** 2 - radius ** 2;
      const hit = b * b - c >= 0 ? b - Math.sqrt(b * b - c) : null;
      const far = hit ?? 440;
      scene.step(
        hit === null ? "This ray misses the ball. The dot in the picture stays empty." : "This ray hits the ball after " + Math.round(hit) + ". The dot gets the color of the ball.",
        [
          { id: "ball", kind: "circle", x: centerX, y: centerY, width: 2 * radius, height: 2 * radius, text: "", state: hit === null ? undefined : "done" },
          dot("eye", 0, 0, "", "focus", 18),
          dot("end", dx * far, dy * far, "", hit === null ? "wrong" : "compare", 12),
          dot("corner1", 0, -230, "", undefined, 1),
          dot("corner2", 440, 230, "", undefined, 1),
        ],
        [{ id: "ray", from: "eye", to: "end", arrow: true, state: hit === null ? "wrong" : "focus" }],
      );
    }
    return scene.frames;
  },
};

const light: Animation = {
  title: "The lamp moves around the surface",
  frames() {
    const scene = new Recorder();
    for (const degrees of [0, 30, 60, 90, 120]) {
      const angle = (degrees * Math.PI) / 180;
      const value = Math.max(Math.cos(angle), 0);
      scene.step(
        degrees === 0 ? "The light comes from straight ahead. The surface has the full brightness 1." : degrees < 90 ? "An angle of " + degrees + " degrees: the brightness is " + value.toFixed(2) + "." : degrees === 90 ? "The light comes from the side. The brightness is 0." : "The light comes from behind. The surface stays dark.",
        [
          { id: "surface", kind: "box", x: 0, y: 8, width: 200, height: 16, text: "", state: value > 0.7 ? "done" : value > 0 ? "compare" : "muted" },
          dot("point", 0, 0, "", undefined, 6),
          dot("tip", 0, -90, "", undefined, 4),
          label("normal", "normal", 0, -108),
          dot("lamp", 150 * Math.sin(angle), -150 * Math.cos(angle), "☼", "focus", 34),
          dot("corner1", -160, -170, "", undefined, 1),
          dot("corner2", 170, 110, "", undefined, 1),
        ],
        [
          { id: "normal-line", from: "point", to: "tip", arrow: true },
          { id: "light", from: "lamp", to: "point", arrow: true, state: degrees > 90 ? "muted" : "focus" },
        ],
      );
    }
    return scene.frames;
  },
};

const nearest: Animation = {
  title: "Which example is the closest one?",
  frames() {
    const scene = new Recorder();
    const examples = [[40, 40, "r"], [110, 20, "r"], [70, 120, "r"], [250, 60, "b"], [300, 140, "b"], [220, 160, "b"]] as const;
    const [x, y] = [180, 90];
    let best = -1;
    const distance = (index: number): number => Math.round(Math.hypot((examples[index] as readonly [number, number, string])[0] - x, (examples[index] as readonly [number, number, string])[1] - y));
    const show = (caption: string, current = -1, answer = "?"): void => {
      const links: Link[] = [current, best].filter((index, position, all) => index >= 0 && all.indexOf(index) === position).map((index) => ({ id: "line" + index, from: "new", to: "example" + index, text: String(distance(index)), state: index === best ? "done" : "focus" }));
      scene.step(caption, [...examples.map(([ex, ey, name], index) => dot("example" + index, ex, ey, name, index === best ? "done" : index === current ? "focus" : undefined, 30)), dot("new", x, y, answer, "compare", 34)], links);
    };
    show("A new point. Is it r or b?");
    examples.forEach((_, index) => {
      const better = best < 0 || distance(index) < distance(best);
      show("The distance to this example is " + distance(index) + "." + (better ? " This is the closest one so far." : ""), index);
      best = better ? index : best;
    });
    show("The closest example is a " + examples[best]?.[2] + ". So the answer is " + examples[best]?.[2] + ".", -1, examples[best]?.[2]);
    return scene.frames;
  },
};

const centers: Animation = {
  title: "Choose a center, move the center",
  frames() {
    const scene = new Recorder();
    const points = [[30, 40], [60, 20], [70, 70], [20, 90], [260, 50], [300, 80], [250, 110], [310, 130], [150, 100]] as const;
    let places: Array<readonly [number, number]> = [[110, 150], [150, 20]];
    const colors = ["focus", "compare"] as const;
    const groupOf = (x: number, y: number): number => (Math.hypot(x - (places[0] as readonly [number, number])[0], y - (places[0] as readonly [number, number])[1]) <= Math.hypot(x - (places[1] as readonly [number, number])[0], y - (places[1] as readonly [number, number])[1]) ? 0 : 1);
    const show = (caption: string, groups: readonly number[] | null): void =>
      scene.step(
        caption,
        [...points.map(([x, y], index) => dot("point" + index, x, y, "", groups === null ? undefined : colors[groups[index] as 0 | 1], 20)), ...places.map(([x, y], index): Shape => ({ id: "center" + index, kind: "box", x, y, width: 30, height: 30, text: String(index), state: colors[index as 0 | 1] }))],
        groups === null ? [] : points.map((_, index) => ({ id: "link" + index, from: "center" + groups[index], to: "point" + index, state: "muted" as const })),
      );
    show("Some points, and two centers at arbitrary places.", null);
    for (let round = 1; round < 6; round += 1) {
      const groups = points.map(([x, y]) => groupOf(x, y));
      show("Round " + round + ": each point chooses the nearest center.", groups);
      const next = places.map((place, center) => {
        const own = points.filter((_, index) => groups[index] === center);
        return own.length === 0 ? place : ([own.reduce((sum, [x]) => sum + x, 0) / own.length, own.reduce((sum, [, y]) => sum + y, 0) / own.length] as const);
      });
      const still = next.every(([x, y], index) => Math.hypot(x - (places[index] as readonly [number, number])[0], y - (places[index] as readonly [number, number])[1]) < 0.5);
      places = next;
      show(still ? "The centers do not move anymore. The groups are found." : "Each center moves to the middle of its points.", groups);
      if (still) {
        break;
      }
    }
    return scene.frames;
  },
};

/** A line through some points, with the errors as vertical links. */
const POINTS = [[40, 60], [100, 90], [160, 80], [220, 150], [280, 140]] as const;

function plot(a: number, b: number, current = -1): { shapes: Shape[]; links: Link[] } {
  const up = (y: number): number => 200 - y;
  return {
    shapes: [
      dot("left", 0, up(b), "", undefined, 4),
      dot("right", 320, up(a * 320 + b), "", undefined, 4),
      ...POINTS.map(([x, y], index) => dot("point" + index, x, up(y), "", index === current ? "focus" : undefined, 16)),
      ...POINTS.map(([x], index) => dot("on" + index, x, up(a * x + b), "", undefined, 4)),
    ],
    links: [{ id: "line", from: "left", to: "right", state: "done" }, ...POINTS.map((_, index): Link => ({ id: "error" + index, from: "point" + index, to: "on" + index, state: index === current ? "focus" : "wrong" }))],
  };
}

const error: Animation = {
  title: "The errors are the distances to the line",
  frames() {
    const scene = new Recorder();
    const [a, b] = [0.25, 70];
    let sum = 0;
    const show = (caption: string, current = -1): void => {
      const { shapes, links } = plot(a, b, current);
      scene.step(caption, [...shapes, label("sum", "sum of the squares: " + sum, 440, 100)], links);
    };
    show("The points are the data, and the green line is a guess.");
    POINTS.forEach(([x, y], index) => {
      const wrong = a * x + b - y;
      sum += wrong * wrong;
      show("The line says " + (a * x + b) + ", but the value is " + y + ". The squared error is " + wrong * wrong + ".", index);
    });
    show("Divide by the number of points: the mean error is " + sum / POINTS.length + ".");
    return scene.frames;
  },
};

const descent: Animation = {
  title: "Step by step down into the valley",
  numbers: { label: "Size of the steps, in percent", initial: [20], count: [1, 1] },
  frames([percent = 0]) {
    const scene = new Recorder();
    const rate = Math.min(Math.max(percent, 1), 110) / 100;
    const height = (x: number): number => (x * x) / 90;
    let x = -130;
    const show = (caption: string, state: State): void =>
      scene.step(
        caption,
        [
          ...Array.from({ length: 31 }, (_, index) => (index - 15) * 10).map((place) => dot("valley" + place, place, -height(place), "", "muted", 4)),
          dot("ball", x, -height(x) - 14, "", state, 24),
          label("value", "error: " + height(x).toFixed(1), 0, 40),
        ],
        Array.from({ length: 30 }, (_, index) => (index - 15) * 10).map((place) => ({ id: "ground" + place, from: "valley" + place, to: "valley" + (place + 10), state: "muted" as const })),
      );
    show("The height is the error. The ball does not see the valley, but it feels the slope.", "focus");
    for (let step = 1; step <= 12; step += 1) {
      const before = height(x);
      x = Math.min(Math.max(x - rate * x * 1.8, -150), 150);
      const after = height(x);
      if (after < 0.05) {
        show("After " + step + " steps, it has arrived. Here, the slope is 0.", "done");
        break;
      }
      show("Step " + step + " against the slope." + (after > before ? " It jumped too far: the error is larger than before!" : Math.abs(x) < 30 ? " The flatter it is, the smaller the steps." : ""), after > before ? "wrong" : "focus");
    }
    return scene.frames;
  },
};

const neuron: Animation = {
  title: "Shall I go for a walk?",
  frames() {
    const scene = new Recorder();
    const names = ["sun", "friend", "rain"];
    const weights = [2, 3, -5];
    const bias = -1;
    for (const inputs of [[1, 0, 0], [1, 1, 1]]) {
      let sum = bias;
      const show = (caption: string, current = -1, answer = ""): void =>
        scene.step(
          caption,
          [
            ...names.map((name, index): Shape => ({ id: name, kind: "circle", x: 0, y: index * 70, width: 40, height: 40, text: String(inputs[index]), note: name, state: inputs[index] === 1 ? "focus" : "muted" })),
            { id: "neuron", kind: "circle", x: 200, y: 70, width: 64, height: 64, text: String(sum), note: "bias " + bias, state: answer === "" ? "compare" : answer === "1" ? "done" : "wrong" },
            { id: "answer", kind: "box", x: 320, y: 70, width: 44, text: answer, state: answer === "1" ? "done" : undefined },
          ],
          [
            ...names.map((name, index): Link => ({ id: "from-" + name, from: name, to: "neuron", text: String(weights[index]), arrow: true, state: index === current ? "focus" : inputs[index] === 1 ? undefined : "muted" })),
            { id: "out", from: "neuron", to: "answer", arrow: true },
          ],
        );
      show("The inputs are " + inputs.join(", ") + ". The sum begins with the bias.");
      inputs.forEach((input, index) => {
        sum += input * (weights[index] as number);
        show(names[index] + ": " + input + " · " + weights[index] + " = " + input * (weights[index] as number) + ". The sum is " + sum + ".", index);
      });
      show(sum > 0 ? sum + " is greater than 0. The neuron fires: go for a walk!" : sum + " is not greater than 0. The neuron stays quiet.", -1, sum > 0 ? "1" : "0");
    }
    return scene.frames;
  },
};

export const pictureAnimations: Record<string, Animation> = {
  "graphics-rectangle": rectangle,
  "graphics-line": line,
  "graphics-fill": fill,
  "graphics-rotate": rotate,
  "graphics-project": project,
  "graphics-ray": ray,
  "graphics-light": light,
  "learning-nearest": nearest,
  "learning-centers": centers,
  "learning-error": error,
  "learning-descent": descent,
  "learning-neuron": neuron,
};
