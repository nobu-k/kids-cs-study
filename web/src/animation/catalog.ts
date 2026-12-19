/** All animations. A section refers to one by its id, in section.toml. */
import { circuitAnimations } from "./circuits.js";
import { computerAnimations } from "./computer.js";
import { operatingSystemAnimations } from "./operating_system.js";
import { threadAnimations } from "./threads.js";
import { languageAnimations } from "./language.js";
import { automataAnimations } from "./automata.js";
import { networkAnimations } from "./network.js";
import { secretAnimations } from "./secrets.js";
import { dataAnimations } from "./data.js";
import { pictureAnimations } from "./pictures.js";
import { languageModelAnimations } from "./language_model.js";
import { structureStories } from "./structure_stories.js";
import { algorithmStories } from "./algorithm_stories.js";
import { projectStories } from "./project_stories.js";
import { systemStories } from "./system_stories.js";
import { sqlAnimations } from "./sql_stories.js";
import { sqlJoinAnimations } from "./sql_join_stories.js";
import { databaseStories } from "./database_stories.js";
import { kernelStories } from "./kernel_stories.js";
import { sqlMistakeAnimations } from "./sql_mistake_stories.js";
import { arrayTechniqueAnimations } from "./array_techniques.js";
import { balancedTreeAnimations } from "./balanced_tree.js";
import { binaryHeapAnimations } from "./binary_heap.js";
import { calculatorAnimations } from "./calculator.js";
import { costAnimations } from "./cost.js";
import { neverFinishesAnimations } from "./never_finishes.js";
import { dynamicProgrammingAnimations } from "./dynamic_programming.js";
import { graphAnimations } from "./graph.js";
import { graphSearchAnimations } from "./graph_search.js";
import { hashMapAnimations } from "./hash_map.js";
import { huffmanAnimations } from "./huffman.js";
import { linkedListAnimations } from "./linked_list.js";
import { lruCacheAnimations } from "./lru_cache.js";
import { mazeAnimations } from "./maze.js";
import { puzzleAnimations } from "./puzzles.js";
import { queueAnimations } from "./queue.js";
import { recursionAnimations } from "./recursion.js";
import type { Animation } from "./scene.js";
import { searchingAnimations } from "./searching.js";
import { searchTreeAnimations } from "./search_tree.js";
import { shortestPathsAnimations } from "./shortest_paths.js";
import { sortingAnimations } from "./sorting.js";
import { spellCheckerAnimations } from "./spell_checker.js";
import { stackAnimations } from "./stack.js";
import { trieAnimations } from "./trie.js";
import { unionFindAnimations } from "./union_find.js";
import { vectorAnimations } from "./vector.js";

export const ANIMATIONS: Readonly<Record<string, Animation>> = {
  ...costAnimations,
  ...neverFinishesAnimations,
  ...vectorAnimations,
  ...searchingAnimations,
  ...sortingAnimations,
  ...arrayTechniqueAnimations,
  ...unionFindAnimations,
  ...dynamicProgrammingAnimations,
  ...trieAnimations,
  ...lruCacheAnimations,
  ...huffmanAnimations,
  ...calculatorAnimations,
  ...spellCheckerAnimations,
  ...stackAnimations,
  ...queueAnimations,
  ...linkedListAnimations,
  ...hashMapAnimations,
  ...binaryHeapAnimations,
  ...recursionAnimations,
  ...searchTreeAnimations,
  ...balancedTreeAnimations,
  ...graphAnimations,
  ...graphSearchAnimations,
  ...shortestPathsAnimations,
  ...mazeAnimations,
  ...puzzleAnimations,
  ...sqlMistakeAnimations,
  ...kernelStories,
  ...databaseStories,
  ...sqlJoinAnimations,
  ...sqlAnimations,
  ...systemStories,
  ...projectStories,
  ...algorithmStories,
  ...structureStories,
  ...languageModelAnimations,
  ...pictureAnimations,
  ...dataAnimations,
  ...secretAnimations,
  ...networkAnimations,
  ...automataAnimations,
  ...languageAnimations,
  ...threadAnimations,
  ...operatingSystemAnimations,
  ...computerAnimations,
  ...circuitAnimations,
};
