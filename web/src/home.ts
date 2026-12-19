/** The start page: what there is to learn, what comes next, and the student's progress. */
import { countConflicts, createBackup, readBackup, restoreBackup } from "./backup.js";
import { create } from "./dom.js";
import type { Topic } from "./lessons.js";
import { linkTo, partsOf, type Place } from "./navigation.js";
import { progress } from "./progress.js";
import { ReviewView } from "./review_view.js";

export class HomeView {
  private readonly root: HTMLElement;
  private readonly places: Place[];
  private readonly onRestore: () => void;
  private readonly review: ReviewView;

  /** `onRestore` is called when the student has loaded a backup. */
  constructor(root: HTMLElement, places: Place[], onRestore: () => void) {
    this.root = root;
    this.places = places;
    this.onRestore = onRestore;
    this.review = new ReviewView(places);
  }

  /** Shows the page. `last` is the section that the student has opened last, if any. */
  show(language: string, last: Place | undefined): void {
    const topics = [...new Set(this.places.map((place) => place.topic))];
    const solved = this.places.filter((place) => progress.isSolved(place.path, language));
    const isNew = last === undefined && solved.length === 0;
    this.review.show();
    this.root.replaceChildren(
      create("h2", "", isNew ? "Build it yourself, one small piece at a time" : "Welcome back"),
      ...(isNew ? introduction() : []),
      this.nextStep(language, last, isNew),
      this.review.element,
      ...[...partsOf(topics)].map(([part, partTopics]) => {
        const section = create("section", "home-part");
        const list = create("ul", "cards");
        list.append(...partTopics.map((topic) => this.card(topic, topics, language)));
        section.append(create("h3", "", part), list);
        return section;
      }),
      this.backup(),
      about(),
    );
  }

  private placesIn(topic: Topic): Place[] {
    return this.places.filter((place) => place.topic === topic);
  }

  /** The first section of these that is not solved yet. */
  private firstUnsolved(places: Place[], language: string): Place | undefined {
    return places.find((place) => !progress.isSolved(place.path, language));
  }

  private nextStep(language: string, last: Place | undefined, isNew: boolean): HTMLElement {
    const element = create("p", "next-step");
    // Continue with the last section, or with the next one after it if it is solved.
    const start = last === undefined ? 0 : this.places.indexOf(last);
    const next =
      this.firstUnsolved(this.places.slice(start), language) ?? this.firstUnsolved(this.places, language);
    if (next === undefined) {
      element.append("You have solved every section. Congratulations!");
      return element;
    }
    const link = linkTo(next, isNew ? "Start the course" : "Continue: " + next.topic.title + " › " + next.section.title);
    link.className = "button primary";
    element.append(link);
    return element;
  }

  private card(topic: Topic, topics: Topic[], language: string): HTMLElement {
    const places = this.placesIn(topic);
    const solved = places.filter((place) => progress.isSolved(place.path, language)).length;
    const item = create("li", "card" + (solved === places.length ? " complete" : ""));
    const next = this.firstUnsolved(places, language) ?? (places[0] as Place);
    const title = create("h4");
    title.append(linkTo(next, topic.title));
    const bar = create("progress");
    bar.max = places.length;
    bar.value = solved;
    bar.setAttribute("aria-label", "Solved sections");
    const count = create("span", "count", solved + "/" + places.length);
    const status = create("div", "card-progress");
    status.append(bar, count);
    item.append(title, create("p", "", topic.summary));
    const earlier = topics.filter((other) => topic.after.includes(other.id));
    if (earlier.length > 0) {
      const after = create("p", "after", "Builds on ");
      earlier.forEach((other, index) => {
        const isSolved = this.placesIn(other).every((place) => progress.isSolved(place.path, language));
        after.append(index === 0 ? "" : ", ", other.title + (isSolved ? " ✓" : ""));
      });
      item.append(after);
    }
    item.append(status);
    return item;
  }

  private backup(): HTMLElement {
    const section = create("section", "home-part backup");
    const save = create("button", "", "Save to a file");
    save.type = "button";
    save.addEventListener("click", () => {
      const now = new Date();
      const link = create("a");
      link.href = URL.createObjectURL(new Blob([createBackup(now)], { type: "application/json" }));
      link.download = "cs-study-" + now.toISOString().slice(0, 10) + ".json";
      link.click();
      URL.revokeObjectURL(link.href);
    });

    const file = create("input");
    file.type = "file";
    file.accept = ".json,application/json";
    file.hidden = true;
    const load = create("button", "", "Load a file");
    load.type = "button";
    load.addEventListener("click", () => file.click());
    const message = create("p", "message");
    message.setAttribute("role", "status");
    file.addEventListener("change", () => {
      const chosen = file.files?.[0];
      file.value = "";
      chosen?.text().then(
        (text) => (message.textContent = this.restore(text)),
        () => (message.textContent = "The file cannot be read."),
      );
    });
    const buttons = create("p", "buttons");
    buttons.append(save, load, file);
    section.append(
      create("h3", "", "Your code and progress"),
      create(
        "p",
        "",
        "They are stored only in this browser. Save them to a file to keep a copy, or to continue in another browser or on another computer.",
      ),
      buttons,
      message,
    );
    return section;
  }

  /** Loads a backup, and returns a message about it. */
  private restore(text: string): string {
    let items: Record<string, string>;
    try {
      items = readBackup(text);
    } catch (error) {
      return error instanceof Error ? error.message : String(error);
    }
    const conflicts = countConflicts(items);
    const question =
      "The file contains other code than this browser for " +
      (conflicts === 1 ? "one section" : conflicts + " sections") +
      ". Replace the code in this browser?";
    if (conflicts > 0 && !window.confirm(question)) {
      return "Nothing was changed.";
    }
    restoreBackup(items);
    // Shows this page again, with the new progress.
    this.onRestore();
    this.root.querySelector(".message")?.append("The file was loaded.");
    return "";
  }
}

function introduction(): HTMLElement[] {
  const steps = create("ol", "how-to");
  for (const text of [
    "Each section asks you to write one small piece, such as one method of a data structure.",
    "Press Run. The tests tell you whether it works, and show what went wrong if it does not.",
    "Press Step through to watch your Python code line by line, with a picture of its data.",
    "Stuck? There are hints, and an answer if you need it. Many sections have an animation, too.",
  ]) {
    steps.append(create("li", "", text));
  }
  return [steps];
}

/** The licenses must be available with the software that the site contains. */
function about(): HTMLElement {
  const element = create("p", "about", "Python and SQL run in your browser with Pyodide and SQLite. ");
  const link = create("a", "", "Licenses of this software");
  link.href = "licenses.txt";
  element.append(link);
  return element;
}
