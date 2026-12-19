/** The list of all sections, with marks for those that the student has solved. */
import { create } from "./dom.js";
import type { Section, Topic } from "./lessons.js";
import { progress } from "./progress.js";
import { addressOf } from "./router.js";

/** A section together with the topic it belongs to. */
export interface Place {
  topic: Topic;
  section: Section;
  /** Identifies the section in addresses and in localStorage. */
  path: string;
}

export function placesOf(topics: Topic[]): Place[] {
  return topics.flatMap((topic) =>
    topic.sections.map((section) => ({ topic, section, path: topic.id + "/" + section.id })),
  );
}

/** A link to a section. */
export function linkTo(place: Place, text: string): HTMLAnchorElement {
  const link = create("a", "", text);
  link.href = addressOf(place.path);
  return link;
}

/** The topics of each part of the course, in order. */
export function partsOf(topics: Topic[]): Map<string, Topic[]> {
  const parts = new Map<string, Topic[]>();
  for (const topic of topics) {
    parts.set(topic.part, [...(parts.get(topic.part) ?? []), topic]);
  }
  return parts;
}

interface Entry {
  place: Place;
  link: HTMLAnchorElement;
  item: HTMLElement;
  /** What the search looks at. */
  text: string;
}

interface Group {
  topic: Topic;
  details: HTMLDetailsElement;
  count: HTMLElement;
  entries: Entry[];
  /** Whether the group was unfolded before the search. */
  wasOpen: boolean;
}

export class Navigation {
  private readonly root: HTMLElement;
  private readonly groups: Group[];
  private readonly parts: { element: HTMLElement; groups: Group[] }[] = [];
  private readonly search = create("input");
  private readonly nothing = create("p", "nothing", "No section fits.");
  private isSearching = false;

  /** Fills `root` with the list. */
  constructor(root: HTMLElement, places: Place[]) {
    this.root = root;
    const topics = [...new Set(places.map((place) => place.topic))];
    this.groups = topics.map((topic) =>
      createGroup(
        topic,
        places.filter((place) => place.topic === topic),
      ),
    );
    for (const [part, partTopics] of partsOf(topics)) {
      const element = create("section", "part");
      const groups = this.groups.filter((group) => partTopics.includes(group.topic));
      element.append(create("h3", "", part), ...groups.map((group) => group.details));
      this.parts.push({ element, groups });
    }

    this.search.type = "search";
    this.search.placeholder = "Search";
    this.search.autocomplete = "off";
    this.search.setAttribute("aria-label", "Search the sections");
    this.search.addEventListener("input", () => this.filter(this.search.value));
    this.nothing.hidden = true;
    root.replaceChildren(this.search, this.nothing, ...this.parts.map((part) => part.element));
  }

  /** Shows only the sections that contain all words of `text`. */
  private filter(text: string): void {
    const words = text.toLowerCase().split(/\s+/).filter((word) => word !== "");
    const isSearching = words.length > 0;
    for (const group of this.groups) {
      if (isSearching && !this.isSearching) {
        group.wasOpen = group.details.open;
      }
      for (const entry of group.entries) {
        entry.item.hidden = !words.every((word) => entry.text.includes(word));
      }
      const isEmpty = group.entries.every((entry) => entry.item.hidden);
      group.details.hidden = isEmpty;
      group.details.open = isSearching ? !isEmpty : group.wasOpen;
    }
    for (const { element, groups } of this.parts) {
      element.hidden = groups.every((group) => group.details.hidden);
    }
    this.nothing.hidden = this.parts.some((part) => !part.element.hidden);
    this.isSearching = isSearching;
  }

  /** Highlights the current section, or none. */
  select(path: string | null): void {
    for (const group of this.groups) {
      for (const { place, link } of group.entries) {
        if (place.path === path) {
          link.setAttribute("aria-current", "page");
          group.details.open = true;
          group.wasOpen = true;
          this.scrollTo(link);
        } else {
          link.removeAttribute("aria-current");
        }
      }
    }
  }

  /** Scrolls the list, but not the page. */
  private scrollTo(link: HTMLElement): void {
    const [list, box] = [this.root.getBoundingClientRect(), link.getBoundingClientRect()];
    if (box.top < list.top || box.bottom > list.bottom) {
      this.root.scrollTop += box.top - list.top - list.height / 3;
    }
  }

  /** Shows which sections are solved in `language`. */
  update(language: string): void {
    for (const { entries, count } of this.groups) {
      let solved = 0;
      for (const { place, link } of entries) {
        const languages = progress.languagesOf(place.path);
        const isSolved = progress.isSolved(place.path, language);
        solved += isSolved ? 1 : 0;
        link.classList.toggle("solved", isSolved);
        link.classList.toggle("solved-otherwise", !isSolved && languages.length > 0);
        link.setAttribute("aria-description", isSolved ? "solved" : languages.length > 0 ? "solved in another language" : "");
      }
      count.textContent = solved + "/" + entries.length;
      count.title = solved + " of " + entries.length + " sections solved";
      count.classList.toggle("complete", solved === entries.length);
    }
  }
}

function createGroup(topic: Topic, places: Place[]): Group {
  const count = create("span", "count");
  const heading = create("summary");
  heading.title = topic.summary;
  heading.append(create("span", "", topic.title), count);
  const list = create("ol");
  const entries = places.map((place, index): Entry => {
    const { section } = place;
    const link = linkTo(place, index + 1 + ". " + section.title);
    link.title = section.summary;
    const item = create("li");
    item.append(link);
    const text = [topic.title, section.title, section.summary, section.id.replaceAll("_", " ")].join(" ").toLowerCase();
    return { place, link, item, text };
  });
  list.append(...entries.map((entry) => entry.item));
  const details = create("details");
  details.append(heading, list);
  return { topic, details, count, entries, wasOpen: false };
}
