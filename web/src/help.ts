/** Help for students who are stuck: hints, one after the other, and then an answer. */
import { create } from "./dom.js";

export class HelpView {
  private readonly root: HTMLElement;
  private readonly revealed = create("div", "revealed");
  private readonly button = create("button");
  private hints: string[] = [];
  private answer: string | undefined;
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
  show(hintsHtml: string[], answer: string | undefined): void {
    this.hints = hintsHtml;
    this.answer = answer;
    this.visible = 0;
    this.render();
  }

  /** Exchanges the answer, e.g. because the student has chosen another language. */
  setAnswer(answer: string | undefined): void {
    this.answer = answer;
    this.render();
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
      const code = create("pre", "answer", this.answer.replace(/\n$/, ""));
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
