/** Asks questions about sections that the student has solved some days ago. */
import { create } from "./dom.js";
import type { Question } from "./lessons.js";
import { linkTo, type Place } from "./navigation.js";
import { progress } from "./progress.js";
import { review } from "./review.js";

/** More questions at once would be tiring. The others come the next time. */
const MAX_SECTIONS = 10;

/** One question of the current round. */
interface Item {
  place: Place;
  question: Question;
  /** Whether the student has chosen a wrong answer before, and is asked again. */
  again: boolean;
}

export class ReviewView {
  readonly element = create("section", "home-part review");
  private readonly places: Place[];
  private items: Item[] = [];
  private wrong = new Set<Place>();
  private position = 0;
  private count = 0;

  constructor(places: Place[]) {
    this.places = places.filter((place) => place.section.questions.length > 0);
    this.element.setAttribute("aria-label", "Review");
  }

  /** Offers the questions that are due. */
  show(): void {
    const now = new Date();
    const solved = this.places.filter((place) => progress.languagesOf(place.path).length > 0);
    const due = solved.filter((place) => review.isDue(place.path, now)).slice(0, MAX_SECTIONS);
    this.element.hidden = solved.length === 0;
    if (due.length === 0) {
      const days = review.daysLeft(solved.map((place) => place.path), now);
      this.element.replaceChildren(heading(), create("p", "", nextTime(days)));
      return;
    }
    this.items = due.flatMap((place) =>
      place.section.questions.map((question) => ({ place, question, again: false })),
    );
    this.count = this.items.length;
    this.position = 0;
    this.wrong = new Set();
    const text =
      (this.count === 1 ? "One question" : this.count + " questions") +
      " about what you have solved some time ago. Answering from memory helps you to keep it.";
    const start = button("Start the review", () => this.ask());
    this.element.replaceChildren(heading(), create("p", "", text), start);
  }

  private ask(): void {
    const item = this.items[this.position];
    if (item === undefined) {
      this.finish();
      return;
    }
    const number = item.again ? "Once more" : "Question " + (this.position + 1) + " of " + this.count;
    const title = create("h4", "", number + ": " + item.place.topic.title);
    title.tabIndex = -1;
    const choices = create("div", "choices");
    const reaction = create("div", "reaction");
    reaction.setAttribute("aria-live", "polite");
    const buttons = item.question.choicesHtml.map((html, index) => {
      const choice = button("", () => this.answer(item, index === 0, choice, buttons, reaction));
      // Trusted HTML: rendered from Markdown at build time. A button cannot contain a paragraph.
      choice.innerHTML = html.replace(/^<p>|<\/p>\s*$/g, "");
      return choice;
    });
    choices.append(...mixed(buttons));
    this.element.replaceChildren(heading(), title, htmlOf(item.question.questionHtml), choices, reaction);
    title.focus({ preventScroll: true });
  }

  private answer(
    item: Item,
    isRight: boolean,
    chosen: HTMLButtonElement,
    choices: HTMLButtonElement[],
    reaction: HTMLElement,
  ): void {
    choices.forEach((choice, index) => {
      choice.disabled = true;
      choice.classList.toggle("right", index === 0);
    });
    chosen.classList.toggle("wrong", !isRight);
    if (!isRight) {
      this.wrong.add(item.place);
      this.items.push({ ...item, again: true });
    }
    this.position += 1;
    const isLastOfSection = !this.items.slice(this.position).some((other) => other.place === item.place && !other.again);
    if (!item.again && isLastOfSection) {
      review.record(item.place.path, !this.wrong.has(item.place), new Date());
    }

    const verdict = create("strong", isRight ? "ok" : "failed", isRight ? "✓ Right." : "✗ Not quite.");
    const next = button(this.position < this.items.length ? "Next question" : "Finish", () => this.ask());
    next.classList.add("primary");
    const link = linkTo(item.place, "Read the section again: " + item.place.section.title);
    const actions = create("p", "actions");
    actions.append(next, link);
    reaction.replaceChildren(verdict, htmlOf(item.question.explanationHtml), actions);
    next.focus({ preventScroll: true });
    actions.scrollIntoView({ block: "nearest" });
  }

  private finish(): void {
    const { count, wrong } = this;
    this.show();
    const message =
      wrong.size === 0
        ? "Very good! You remember " + (count === 1 ? "it." : "everything.")
        : "Done. The questions about " +
          [...wrong].map((place) => place.topic.title + " › " + place.section.id).join(", ") +
          " come back tomorrow.";
    this.element.querySelector("h3")?.after(create("p", "ok", message));
  }
}

function heading(): HTMLElement {
  return create("h3", "", "Do you still remember?");
}

function nextTime(days: number | null): string {
  if (days === null) {
    return "You have answered all questions about the sections that you have solved.";
  }
  const when = days <= 1 ? "tomorrow" : "in " + days + " days";
  return "There is nothing to review today. The next questions about the sections that you have solved come " + when + ".";
}

function button(text: string, onClick: () => void): HTMLButtonElement {
  const element = create("button", "", text);
  element.type = "button";
  element.addEventListener("click", onClick);
  return element;
}

/** Trusted HTML: rendered from Markdown at build time. */
function htmlOf(html: string): HTMLElement {
  const element = create("div", "text");
  element.innerHTML = html;
  return element;
}

/** The same items in a random order. */
function mixed<T>(items: T[]): T[] {
  const result = [...items];
  for (let i = result.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [result[i], result[j]] = [result[j] as T, result[i] as T];
  }
  return result;
}
