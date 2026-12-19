/** The list of all sections, with marks for those that the student has solved. */
import { create } from "./dom.js";
import type { Section, Topic } from "./lessons.js";
import { storage } from "./storage.js";

/** A section together with the topic it belongs to. */
export interface Place {
  topic: Topic;
  section: Section;
  /** Identifies the section in URLs and in localStorage. */
  path: string;
}

export function placesOf(topics: Topic[]): Place[] {
  return topics.flatMap((topic) =>
    topic.sections.map((section) => ({ topic, section, path: topic.id + "/" + section.id })),
  );
}

/** Remembers in which sections the student's code has passed the tests. */
export const progress = {
  isSolved(path: string): boolean {
    return storage.get("solved." + path) !== null;
  },
  /** Adds `language` to the languages in which the section is solved. */
  markSolved(path: string, language: string): void {
    const known = storage.get("solved." + path);
    const languages = new Set(known === null ? [] : known.split(","));
    languages.add(language);
    storage.set("solved." + path, [...languages].join(","));
  },
};

export class Navigation {
  private readonly places: Place[];
  private readonly total: HTMLElement;
  private readonly links = new Map<string, HTMLAnchorElement>();
  private readonly counts = new Map<Topic, HTMLElement>();

  /** Fills `root` with the list, and `total` with the progress in the whole course. */
  constructor(root: HTMLElement, total: HTMLElement, places: Place[]) {
    this.places = places;
    this.total = total;
    const topics = [...new Set(places.map((place) => place.topic))];
    const parts = [...new Set(topics.map((topic) => topic.part))];
    root.replaceChildren(
      ...parts.map((part) => {
        const element = create("section", "part");
        element.append(create("h3", "", part));
        element.append(...topics.filter((topic) => topic.part === part).map((topic) => this.topicElement(topic)));
        return element;
      }),
    );
    this.update();
  }

  private topicElement(topic: Topic): HTMLElement {
    const title = create("span", "", topic.title);
    const count = create("span", "count");
    this.counts.set(topic, count);
    const heading = create("summary");
    heading.title = topic.summary;
    heading.append(title, count);
    const list = create("ol");
    const places = this.places.filter((place) => place.topic === topic);
    list.append(
      ...places.map(({ section, path }, index) => {
        const link = create("a", "", index + 1 + ". " + section.title);
        link.href = "#section=" + path;
        link.title = section.summary;
        this.links.set(path, link);
        const item = create("li");
        item.append(link);
        return item;
      }),
    );
    const details = create("details");
    details.append(heading, list);
    return details;
  }

  /** Highlights the current section. */
  select(path: string): void {
    for (const [linkPath, link] of this.links) {
      if (linkPath === path) {
        link.setAttribute("aria-current", "page");
        link.closest("details")?.setAttribute("open", "");
      } else {
        link.removeAttribute("aria-current");
      }
    }
  }

  /** Shows which sections are solved. */
  update(): void {
    let solvedInCourse = 0;
    for (const [topic, count] of this.counts) {
      const places = this.places.filter((place) => place.topic === topic);
      const solved = places.filter((place) => progress.isSolved(place.path));
      solvedInCourse += solved.length;
      count.textContent = solved.length + "/" + places.length;
      count.title = solved.length + " of " + places.length + " sections solved";
      count.classList.toggle("complete", solved.length === places.length);
    }
    for (const [path, link] of this.links) {
      const solved = progress.isSolved(path);
      link.classList.toggle("solved", solved);
      if (solved) {
        link.setAttribute("aria-description", "solved");
      }
    }
    this.total.textContent = solvedInCourse + " of " + this.places.length + " sections solved";
  }
}
