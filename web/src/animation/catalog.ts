/** All animations. A section refers to one by its id, in section.toml. */
import { calculatorAnimations } from "./calculator.js";
import { dynamicProgrammingAnimations } from "./dynamic_programming.js";
import { huffmanAnimations } from "./huffman.js";
import { lruCacheAnimations } from "./lru_cache.js";
import { queueAnimations } from "./queue.js";
import type { Animation } from "./scene.js";
import { sortingAnimations } from "./sorting.js";
import { spellCheckerAnimations } from "./spell_checker.js";
import { stackAnimations } from "./stack.js";
import { trieAnimations } from "./trie.js";
import { unionFindAnimations } from "./union_find.js";
import { vectorAnimations } from "./vector.js";

export const ANIMATIONS: Readonly<Record<string, Animation>> = {
  ...vectorAnimations,
  ...sortingAnimations,
  ...unionFindAnimations,
  ...dynamicProgrammingAnimations,
  ...trieAnimations,
  ...lruCacheAnimations,
  ...huffmanAnimations,
  ...calculatorAnimations,
  ...spellCheckerAnimations,
  ...stackAnimations,
  ...queueAnimations,
};
