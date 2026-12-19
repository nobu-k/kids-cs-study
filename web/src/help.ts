/** Help for students who are stuck: hints, one after the other, and then an answer. */
import { create } from "./dom.js";
import { highlighted } from "./highlight.js";

export class HelpView {
  private readonly root: HTMLElement;
  private readonly revealed = create("div", "revealed");
  private readonly button = create("button");
  private hints: string[] = [];
  private answer: string | undefined;
  private language = "";
  /** How many hints are visible; one more than there are hints means: the answer, too. */
  private visible = 0;

  constructor(root: HTMLElement) {
    this.root = root;
    this.button.type = "button";
    this.button.addEventListener("click", () => {
      this.visible += 1;
      this.render();
    });
    this.revealed.setAttribute("aria-live", "polite");
    root.replaceChildren(this.revealed, this.button);
  }

  /** Offers help for a section. Nothing is revealed at first. */
  show(hintsHtml: string[]): void {
    this.hints = hintsHtml;
    this.visible = 0;
    this.render();
  }

  /** Sets the answer in the language that the student has chosen. */
  setAnswer(answer: string | undefined, language: string): void {
    this.answer = answer;
    this.language = language;
    this.render();
  }

  /** Shows the answer and all hints, for students who have solved the exercise. */
  showAnswer(): void {
    this.visible = this.hints.length + 1;
    this.render();
    this.revealed.lastElementChild?.scrollIntoView({ block: "nearest" });
  }

  private render(): void {
    const children: HTMLElement[] = this.hints.slice(0, this.visible).map((html, index) => {
      const hint = create("div", "hint");
      const text = create("div");
      // Trusted HTML: rendered from the section's Markdown at build time.
      text.innerHTML = html;
      hint.append(create("strong", "", "Hint " + (index + 1)), text);
      return hint;
    });
    if (this.visible > this.hints.length && this.answer !== undefined) {
      const code = create("pre", "answer");
      code.append(...highlighted(this.answer.replace(/\n$/, ""), this.language));
      const hint = create("div", "hint");
      hint.append(create("strong", "", "One possible answer"), code);
      children.push(hint);
    }
    this.revealed.replaceChildren(...children);

    if (this.visible < this.hints.length) {
      this.button.textContent = this.visible === 0 ? "Show a hint" : "Show another hint";
    } else {
      this.button.textContent = "Show an answer";
    }
    this.button.hidden = this.visible > this.hints.length || (this.visible === this.hints.length && !this.answer);
    this.root.hidden = this.hints.length === 0 && !this.answer;
  }
}
