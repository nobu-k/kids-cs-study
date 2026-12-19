/** Remembers in which sections the student's code has passed the tests. */
import { storage } from "./storage.js";

export const progress = {
  /** The languages in which the section is solved. */
  languagesOf(path: string): string[] {
    const languages = storage.get("solved." + path);
    return languages === null ? [] : languages.split(",");
  },
  /** A section in SQL has no other language, so it counts for all of them. */
  isSolved(path: string, language: string): boolean {
    const languages = this.languagesOf(path);
    return languages.includes(language) || languages.includes("sql");
  },
  markSolved(path: string, language: string): void {
    const languages = new Set(this.languagesOf(path));
    languages.add(language);
    storage.set("solved." + path, [...languages].join(","));
  },
};
