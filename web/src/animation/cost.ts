/** Animations for the topic "How fast is it?". */
import { label, tree, type TreeNode } from "./layout.js";
import { Recorder, type Animation, type State } from "./scene.js";

const grains: Animation = {
  title: "Two calls each, or one",
  frames() {
    const fields = 5;
    const scene = new Recorder();
    const levels: string[][] = [];
    const build = (field: number, id: string): TreeNode => {
      (levels[fields - field] ??= []).push(id);
      const children = field === 1 ? [] : [build(field - 1, id + "a"), build(field - 1, id + "b")];
      return { id, text: String(field), children };
    };
    const root = build(fields, "call");
    const { shapes, links } = tree(root, { columnWidth: 42 });
    const right = Math.max(...shapes.map((shape) => shape.x));
    const show = (caption: string, visible: ReadonlySet<string>, count: string, states: Record<string, State> = {}): void => {
      scene.step(
        caption,
        [
          ...shapes.filter((shape) => visible.has(shape.id)).map((shape) => ({ ...shape, state: states[shape.id] })),
          label("count", count, right / 2, 330),
        ],
        links.filter((link) => visible.has(link.to)),
      );
    };
    const visible = new Set<string>();
    levels.forEach((ids, depth) => {
      ids.forEach((id) => visible.add(id));
      const field = fields - depth;
      const caption =
        depth === 0
          ? "Someone asks for the grains on field 5."
          : "Each of these calls asks for field " + field + " twice. That makes " + ids.length + " more calls.";
      show(caption, visible, "calls: " + visible.size, Object.fromEntries(ids.map((id) => [id, "focus" as const])));
    });
    show("31 calls for field 5. With each field, the number doubles: more than a billion for field 30.", visible, "calls: " + visible.size);
    const second = Object.fromEntries([...visible].filter((id) => id.includes("b")).map((id) => [id, "muted" as const]));
    show("But every second call asks a question that has just been answered.", visible, "calls: " + visible.size, second);
    const needed = new Set([...visible].filter((id) => !id.includes("b")));
    show("If the answer is remembered, one call for each field is enough.", needed, "calls: " + needed.size, Object.fromEntries([...needed].map((id) => [id, "done" as const])));
    return scene.frames;
  },
};

export const costAnimations: Record<string, Animation> = {
  "cost-grains": grains,
};
