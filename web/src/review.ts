/**
 * Decides when to ask the questions about a section. They come back after longer and
 * longer times, because remembering something just before it is forgotten helps most.
 */
import { storage } from "./storage.js";

/** After how many days to ask again, the first time, the second time, and so on. */
const PAUSES = [1, 4, 14, 45];

interface Entry {
  /** How often in a row the student has answered all questions of the section. */
  level: number;
  /** The day to ask next, such as 2026-01-31. Empty if it is never necessary again. */
  due: string;
}

export const review = {
  /** Plans the first questions about a section that was just solved, if none are planned. */
  plan(path: string, now: Date): void {
    if (read(path) === null) {
      write(path, 0, now);
    }
  },

  /** Whether it is time for the questions about a solved section. */
  isDue(path: string, now: Date): boolean {
    const entry = read(path);
    // Without an entry, the section was solved before there were questions.
    return entry === null || (entry.due !== "" && entry.due <= dayOf(now));
  },

  /** Plans the next questions about a section after the student has answered them. */
  record(path: string, allRight: boolean, now: Date): void {
    const level = allRight ? (read(path)?.level ?? 0) + 1 : 0;
    write(path, level, now);
  },

  /** In how many days the next questions about these sections come, or null if never. */
  daysLeft(paths: string[], now: Date): number | null {
    const days = paths
      .map((path) => read(path)?.due ?? dayOf(now))
      .filter((due) => due !== "")
      .map((due) => Math.round((Date.parse(due) - Date.parse(dayOf(now))) / 86_400_000));
    return days.length === 0 ? null : Math.max(0, Math.min(...days));
  },
};

function read(path: string): Entry | null {
  const match = /^(\d+),(\d{4}-\d\d-\d\d|)$/.exec(storage.get("review." + path) ?? "");
  return match === null ? null : { level: Number(match[1]), due: match[2] as string };
}

function write(path: string, level: number, now: Date): void {
  const pause = PAUSES[level];
  let due = "";
  if (pause !== undefined) {
    const day = new Date(now);
    day.setDate(day.getDate() + pause);
    due = dayOf(day);
  }
  storage.set("review." + path, level + "," + due);
}

/** The day in the student's time zone. Such texts are in the same order as the days. */
function dayOf(date: Date): string {
  const two = (number: number): string => String(number).padStart(2, "0");
  return date.getFullYear() + "-" + two(date.getMonth() + 1) + "-" + two(date.getDate());
}
