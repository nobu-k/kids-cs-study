/** The content bundle (lessons.json) built by //content:lessons. */

export interface Bundle {
  version: number;
  topics: Topic[];
}

/** For example a data structure. */
export interface Topic {
  id: string;
  title: string;
  summary: string;
  /** The part of the course, e.g. "Puzzles". */
  part: string;
  /** The ids of the topics that this one builds on. */
  after: string[];
  sections: Section[];
}

/** Teaches one thing, for example one method of the topic's data structure. */
export interface Section {
  id: string;
  title: string;
  summary: string;
  /** The description, rendered from Markdown at build time. */
  descriptionHtml: string;
  /** The program for each language id ("python", "rust", ...). */
  code: Record<string, Segment[]>;
  /** Hints, rendered from Markdown at build time. */
  hintsHtml: string[];
  /** For each language id, code that solves the exercise. */
  answer: Record<string, string>;
  /** For each language id, the code that replaces the tests to measure the program. */
  measure: Record<string, string>;
  /** The id of an animation in animation/catalog.ts. */
  animation: string | null;
  /** Questions for students who have solved the section some days ago. */
  questions: Question[];
  /** Earlier ids of the section. Their addresses lead to it, too. */
  formerly: string[];
}

/** A question with answers to choose from, rendered from Markdown at build time. */
export interface Question {
  questionHtml: string;
  /** The first one is right. */
  choicesHtml: string[];
  explanationHtml: string;
}

/** A piece of a program. The program is the concatenation of its segments. */
export interface Segment {
  /**
   * Students edit the "exercise" segment, of which every program has exactly
   * one. The others are read-only.
   */
  kind: "provided" | "exercise" | "tests";
  /** Describes a segment that can be folded; empty for one that cannot. */
  label: string;
  /** Whether the segment is folded at first. */
  collapsed: boolean;
  /** Complete lines: ends with a line break. */
  code: string;
}

/** The lessons.json format version this UI understands (see //tools/content_bundler). */
const FORMAT_VERSION = 5;

export async function loadTopics(url: string): Promise<Topic[]> {
  const response = await fetch(url, { cache: "no-cache" });
  if (!response.ok) {
    throw new Error("Failed to load " + url + ": HTTP " + response.status);
  }
  const bundle = (await response.json()) as Bundle;
  if (bundle.version !== FORMAT_VERSION) {
    throw new Error("Unsupported lessons.json version " + bundle.version);
  }
  if (bundle.topics.length === 0) {
    throw new Error("lessons.json contains no topics");
  }
  return bundle.topics;
}

/** The names of the test functions in a Python program. */
export function testNames(program: Segment[]): string[] {
  const tests = program.find((segment) => segment.kind === "tests")?.code ?? "";
  return [...tests.matchAll(/^def (test_\w+)/gm)].map((match) => match[1] as string);
}

/** The name of a test as it appears in the report (see //content/harness). */
export function testTitle(name: string): string {
  return name.replace(/^test_/, "").replaceAll("_", " ");
}

/** The code students start with. */
export function starterCode(program: Segment[]): string {
  return program.find((segment) => segment.kind === "exercise")?.code ?? "";
}
