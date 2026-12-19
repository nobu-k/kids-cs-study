/**
 * Saves the student's code and progress in a file, and reads such a file. The data
 * stays in the browser otherwise, so this is the way to another browser or
 * computer, or from the web version to the local version.
 */
import { progress } from "./progress.js";
import { storage } from "./storage.js";

/** The beginnings of the keys that belong to a backup. */
const PARTS = ["code.", "solved.", "review."];

interface Backup {
  application: "cs-study";
  version: 1;
  saved: string;
  items: Record<string, string>;
}

export function createBackup(now: Date): string {
  const items: Record<string, string> = {};
  for (const key of PARTS.flatMap((part) => storage.keys(part)).sort()) {
    items[key] = storage.get(key) ?? "";
  }
  const backup: Backup = { application: "cs-study", version: 1, saved: now.toISOString(), items };
  return JSON.stringify(backup, null, 2) + "\n";
}

/** Reads the items of a backup. Throws an error with a message for the user if it is something else. */
export function readBackup(text: string): Record<string, string> {
  let backup: Partial<Backup> | null;
  try {
    backup = JSON.parse(text) as Partial<Backup> | null;
  } catch {
    backup = null;
  }
  if (backup?.application !== "cs-study" || typeof backup.items !== "object" || backup.items === null) {
    throw new Error("This file was not saved by cs-study.");
  }
  if (backup.version !== 1) {
    throw new Error("This file was saved by a newer version of cs-study.");
  }
  const isItem = ([key, value]: [string, unknown]): boolean =>
    typeof value === "string" && PARTS.some((part) => key.startsWith(part));
  return Object.fromEntries(Object.entries(backup.items).filter(isItem));
}

/** How many of the items would replace other code of the student. */
export function countConflicts(items: Record<string, string>): number {
  const isConflict = ([key, value]: [string, string]): boolean =>
    key.startsWith("code.") && ![null, value].includes(storage.get(key));
  return Object.entries(items).filter(isConflict).length;
}

/** Adds the items to the student's code and progress. Nothing that is solved becomes unsolved. */
export function restoreBackup(items: Record<string, string>): void {
  for (const [key, value] of Object.entries(items)) {
    if (key.startsWith("solved.")) {
      const path = key.slice("solved.".length);
      value.split(",").forEach((language) => progress.markSolved(path, language));
    } else if (key.startsWith("code.") || storage.get(key) === null) {
      storage.set(key, value);
    }
  }
}
