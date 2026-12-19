/** Animations for the topic "Network". */
import { graph, itemsOf, label, row, rowLabel } from "./layout.js";
import { Recorder, type Animation, type Shape, type State } from "./scene.js";

const checksum: Animation = {
  title: "A flipped bit changes the sum",
  numbers: { label: "Bytes from 0 to 255", initial: [72, 105, 33], count: [1, 8] },
  frames(numbers) {
    const scene = new Recorder();
    const bytes = numbers.map((number) => ((number % 256) + 256) % 256);
    const show = (caption: string, values: readonly number[], sum: number, options: { current?: number; sent?: number | undefined; state?: State | undefined } = {}): void =>
      scene.step(caption, [
        rowLabel("message", "message", -24, 0),
        ...row(itemsOf(values, "byte"), { notes: null, slots: false, states: options.current === undefined ? {} : { [options.current]: "focus" } }),
        rowLabel("sum-name", "sum", -24, 80),
        { id: "sum", kind: "box", x: 10, y: 80, width: 60, text: String(sum), state: options.state },
        ...(options.sent === undefined ? [] : [{ id: "sent", kind: "box" as const, x: 130, y: 80, width: 60, text: String(options.sent), note: "from the sender" }]),
      ]);
    const add = (values: readonly number[], who: string, sent?: number): number => {
      let sum = 0;
      values.forEach((value, index) => {
        const total = sum + value;
        sum = total % 256;
        show(who + " adds " + value + (total > 255 ? ". The sum " + total + " is too large for a byte: take the remainder, " + sum + "." : "."), values, sum, { current: index, sent });
      });
      return sum;
    };
    const sent = add(bytes, "The sender");
    show("The checksum is " + sent + ". It is sent together with the message.", bytes, sent, { state: "done" });
    const broken = bytes.map((value, index) => (index === 0 ? (value % 8 >= 4 ? value - 4 : value + 4) : value));
    show("On the way, a bit of the first byte flips.", broken, 0, { current: 0, sent });
    const received = add(broken, "The receiver", sent);
    show(received + " is not " + sent + ". Something went wrong, so the message is thrown away.", broken, received, { sent, state: "wrong" });
    return scene.frames;
  },
};

const join: Animation = {
  title: "Every packet knows its place",
  frames() {
    const scene = new Recorder();
    const arriving = [[2, "ld!"], [0, "Hello"], [0, "Hello"], [1, ", wor"]] as const;
    const places = new Map<number, string>();
    const show = (caption: string, current: number, states: Record<number, State> = {}): void =>
      scene.step(caption, [
        rowLabel("arriving", "arriving", -44, 0),
        ...arriving.flatMap(([number, text], index): Shape[] =>
          index < current ? [] : [{ id: "packet" + index, kind: "box", x: (index - Math.max(current, 0)) * 96, y: 0, width: 84, text: number + ": " + text, state: index === current ? "focus" : undefined }],
        ),
        rowLabel("message", "message", -44, 100),
        ...[0, 1, 2].flatMap((number): Shape[] => [
          { id: "place" + number, kind: "slot", x: number * 96, y: 100, width: 88, text: "", note: String(number) },
          ...(places.has(number) ? [{ id: "part" + number, kind: "box" as const, x: number * 96, y: 100, width: 80, height: 36, text: places.get(number) as string, state: states[number] }] : []),
        ]),
      ]);
    show("The message consists of 3 packets. They arrive in some order.", -1);
    arriving.forEach(([number, text], index) => {
      const twice = places.has(number);
      show("Packet " + number + " arrives.", index);
      places.set(number, text);
      show(twice ? "Packet " + number + " is already there. It does no harm." : "Put it in place " + number + ".", index + 1, { [number]: twice ? "compare" : "done" });
    });
    show("No place is empty. The message is complete.", arriving.length, { 0: "done", 1: "done", 2: "done" });
    return scene.frames;
  },
};

const resend: Animation = {
  title: "No confirmation? Try again!",
  frames() {
    const scene = new Recorder();
    let received: string[] = [];
    let sends = 0;
    const show = (caption: string, text: string, x: number, state?: State): void =>
      scene.step(caption, [
        { id: "sender", kind: "box", x: 0, y: 0, width: 80, height: 60, text: "sender", note: "sent " + sends + " times" },
        { id: "receiver", kind: "box", x: 400, y: 0, width: 80, height: 60, text: "receiver", note: received.length === 0 ? "has nothing" : "has " + received.join(", ") },
        ...(text === "" ? [] : [{ id: "moving", kind: "box" as const, x, y: -60, width: 96, height: 32, text, state }]),
      ]);
    show("The sender wants to send packet 7.", "", 0);
    const send = (arrives: boolean, confirmed: boolean): void => {
      sends += 1;
      show("The sender sends packet 7.", "packet 7", 60, "focus");
      if (!arrives) {
        show("It is lost on the way. The sender does not know that.", "packet 7", 200, "wrong");
        show("No confirmation for a while. So the sender tries again.", "", 0);
        return;
      }
      received = ["7"];
      show(sends > 2 ? "The packet arrives again. The receiver already has it, but confirms it once more." : "The packet arrives.", "packet 7", 340, "done");
      show("The receiver sends a confirmation.", "confirmed", 340, "focus");
      if (!confirmed) {
        show("The confirmation is lost! For the sender, it looks the same as before.", "confirmed", 200, "wrong");
        show("Again no confirmation. The sender tries again.", "", 0);
        return;
      }
      show("The confirmation arrives. The sender can go on with packet 8.", "confirmed", 60, "done");
    };
    send(false, false);
    send(true, false);
    send(true, true);
    return scene.frames;
  },
};

const slidingWindow: Animation = {
  title: "The window moves on with the oldest packet",
  frames() {
    const scene = new Recorder();
    const count = 9;
    const size = 4;
    const confirmed = new Set<number>();
    const show = (caption: string, current = -1): void => {
      let start = 0;
      while (confirmed.has(start)) {
        start += 1;
      }
      const end = Math.min(start + size, count);
      scene.step(caption, [
        ...(end > start ? [{ id: "window", kind: "slot" as const, x: ((start + end - 1) / 2) * 44, y: 0, width: (end - start) * 44 + 4, height: 56, text: "" }] : []),
        ...Array.from({ length: count }, (_, number): Shape => ({
          id: "packet" + number,
          kind: "box",
          x: number * 44,
          y: 0,
          width: 36,
          height: 36,
          text: String(number),
          state: number === current ? "focus" : confirmed.has(number) ? "done" : number >= start && number < end ? "compare" : "muted",
        })),
        label("legend", confirmed.size + " of " + count + " are confirmed", 4 * 44, 60),
      ]);
    };
    show("The first four packets are sent at once. The others have to wait.");
    for (const number of [0, 1, 3, 4, 2, 5, 6, 8, 7]) {
      const before = [...Array(count).keys()].find((one) => !confirmed.has(one)) as number;
      confirmed.add(number);
      const after = [...Array(count).keys()].find((one) => !confirmed.has(one)) ?? count;
      show(
        "Packet " + number + " is confirmed. " + (after === count ? "Everything has arrived." : after > before ? "The window moves on and begins at " + after + " now." : "The window stays, because packet " + before + " is still missing."),
        number,
      );
    }
    return scene.frames;
  },
};

const prefix: Animation = {
  title: "The longest beginning wins",
  frames() {
    const scene = new Recorder();
    const table = [["", "Paris"], ["10.", "Berlin"], ["10.7.", "Hamburg"]] as const;
    for (const address of ["10.7.0.5", "10.9.1.1", "99.1.2.3"]) {
      let best = -1;
      const show = (caption: string, current = -1, fits = false): void =>
        scene.step(caption, [
          { id: "address", kind: "box", x: 0, y: 60, width: 110, text: address, note: "address", state: "focus" },
          ...table.flatMap(([start, name], index): Shape[] => {
            const state: State | undefined = index === current ? (fits ? "compare" : "wrong") : index === best ? "done" : undefined;
            return [
              { id: "start" + index, kind: "box", x: 200, y: index * 46, width: 90, text: start === "" ? "(all)" : start, state },
              { id: "name" + index, kind: "box", x: 310, y: index * 46, width: 100, text: name, state },
            ];
          }),
        ]);
      show("A packet for " + address + " arrives. Who gets it next?");
      table.forEach(([start], index) => {
        const fits = address.startsWith(start);
        show(start === "" ? "The first entry is for all addresses." : fits ? "The address begins with " + start + ". This is longer than before." : "The address does not begin with " + start + ".", index, fits);
        best = fits ? index : best;
      });
      show("Send the packet to " + table[best]?.[1] + ".");
    }
    return scene.frames;
  },
};

const routes: Animation = {
  title: "The routers tell each other what they know",
  frames() {
    const scene = new Recorder();
    const names = ["A", "B", "C", "D"];
    const places = [[0, 100], [170, 0], [170, 200], [340, 100]] as const;
    const edges = [{ from: 0, to: 1, weight: 4 }, { from: 0, to: 2, weight: 1 }, { from: 2, to: 1, weight: 2 }, { from: 1, to: 3, weight: 5 }];
    const known: Array<Map<number, number>> = names.map((_, index) => new Map([[index, 0]]));
    const show = (caption: string, states: Record<number, State> = {}, used?: string): void => {
      const { shapes, links } = graph(places, edges, { names, states, linkStates: used === undefined ? {} : { [used]: "focus" } });
      const tables = known.flatMap((distances, router): Shape[] => [
        { id: "head" + router, kind: "circle", x: 440, y: router * 48 + 28, width: 34, height: 34, text: names[router] as string, state: states[router] },
        ...names.map((name, place): Shape => ({ id: "distance" + router + place, kind: "box", x: 490 + place * 50, y: router * 48 + 28, width: 44, height: 34, text: name + " " + (distances.get(place) ?? "?"), state: states[router] === "focus" && distances.has(place) ? "done" : undefined })),
      ]);
      scene.step(caption, [...shapes, ...tables], links);
    };
    show("At first, each router knows only itself. On the right is what it knows.");
    for (let round = 0; round < 3; round += 1) {
      let changed = false;
      for (const { from, to, weight } of edges) {
        for (const [one, other] of [[from, to], [to, from]] as const) {
          const news: string[] = [];
          for (const [place, distance] of known[other] as Map<number, number>) {
            const mine = known[one] as Map<number, number>;
            if (weight + distance < (mine.get(place) ?? Infinity)) {
              mine.set(place, weight + distance);
              news.push(names[place] + " in " + (weight + distance));
            }
          }
          if (news.length > 0) {
            changed = true;
            show(names[other] + " tells " + names[one] + " its distances. New for " + names[one] + ": " + news.join(", ") + ".", { [one]: "focus", [other]: "compare" }, from + "-" + to);
          }
        }
      }
      if (!changed) {
        break;
      }
    }
    show("Nobody learns anything new. All distances are the shortest ones, for example from A to D: 1 + 2 + 5 = 8.");
    return scene.frames;
  },
};

export const networkAnimations: Record<string, Animation> = {
  "network-checksum": checksum,
  "network-join": join,
  "network-resend": resend,
  "network-window": slidingWindow,
  "network-prefix": prefix,
  "network-routes": routes,
};
