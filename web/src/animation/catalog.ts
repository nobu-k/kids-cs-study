/** All animations. A section refers to one by its id, in section.toml. */
import type { Animation } from "./scene.js";
import { sortingAnimations } from "./sorting.js";
import { vectorAnimations } from "./vector.js";

export const ANIMATIONS: Readonly<Record<string, Animation>> = {
  ...vectorAnimations,
  ...sortingAnimations,
};
