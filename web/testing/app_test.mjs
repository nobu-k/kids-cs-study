// Tests the web UI as a whole, see page.mjs.
import assert from "node:assert/strict";
import { test } from "node:test";

import { lessons, openPage, sectionOf } from "./page.mjs";

test("a student solves a section", async () => {
  const page = await openPage("vector/push/");
  assert.ok(page.text("#lesson-title").startsWith("push"));
  assert.ok(page.isVisible("#animation"));

  assert.match(await page.run(), /0 of \d+ tests passed/);
  assert.match(page.text("#status"), /^0 of \d+ tests passed/);
  assert.equal(page.all("#output .test.failed").length, page.all("#output .test").length);
  assert.equal(page.isVisible("#solved"), false);
  assert.equal(page.all("#sidebar a.solved").length, 0);

  page.enter("#editor", sectionOf("vector/push").answer.python);
  assert.match(await page.run(), /All \d+ tests passed/);
  assert.match(page.text("#solved"), /Solved!.*Next: pop/);
  page.button("Compare with another answer").click();
  assert.equal(page.text("#help .answer").trim(), sectionOf("vector/push").answer.python.trim());
  assert.equal(page.all("#sidebar a.solved").length, 1);
  assert.match(page.text("#progress"), /^1 of /);
});

test("a failed test shows the difference and leads to its lines", async () => {
  const page = await openPage("vector/push/");
  const marks = () => page.all("#program .line-mark.error").length;
  const code = sectionOf("vector/push").answer.python;

  page.enter("#editor", code.replace("= value", "= 5"));
  await page.run();
  const wrong = page.all("#output .comparison td.wrong").map((cell) => cell.textContent);
  assert.ok(wrong.length > 0 && wrong.every((text) => text === "5"), String(wrong));
  assert.equal(marks(), 0);
  const tests = page.find("#program details.tests");
  assert.equal(tests.open, false);
  page.click("#output .test.failed .line-link");
  assert.equal(tests.open, true);
  assert.equal(page.all("#program .tests .line-mark.shown").length, 1);

  page.enter("#editor", code.replace("= value", "= valeu"));
  assert.match(await page.run(), /NameError: name 'valeu' is not defined/);
  assert.equal(marks(), 1);
  page.enter("#editor", code);
  assert.equal(marks(), 0);

  page.enter("#editor", code.replace("= value", "= = value"));
  assert.match(await page.run(), /SyntaxError/);
  assert.equal(marks(), 1);
});

test("the steps of a failed test", async () => {
  const page = await openPage("vector/push/");
  assert.equal(page.isVisible("#steps"), false);
  const code = sectionOf("vector/push").answer.python;
  page.enter("#editor", code.replace("if self", "if value != 7 and self").replace("= value", "= value + (value == 2)"));
  assert.match(await page.run(), /1 of \d+ tests passed/);
  page.click("#output .test.failed .step-button");
  await page.until(() => page.isVisible("#steps"));
  assert.equal(page.find("#steps select").selectedOptions[0].textContent, "push adds at the end");
  assert.match(page.text("#steps .steps-calls"), /v\.push\(7\)/);
  assert.equal(page.all("#program .line-mark.current").length, 1);

  const line = () => page.find("#program .line-mark.current").style.getPropertyValue("--line");
  const first = line();
  page.click("#steps .step-controls button:nth-of-type(3)");
  assert.notEqual(line(), first);
  page.enter("#steps input[type=range]", "999");
  assert.match(page.text("#steps .steps-caption"), /The test fails: the elements: expected \[7, 2, 9\], got \[7, 3, 9\]/);

  page.enter("#steps select", "test_push_one_element", "change");
  await page.until(() => page.find("#steps .step-counter").textContent.startsWith("1 /"));
  page.enter("#editor", code);
  assert.equal(page.isVisible("#steps"), false);
  assert.equal(page.all("#program .line-mark.current").length, 0);

  page.enter("#editor", code.replace("= value", "= = value"));
  page.click("#step");
  await page.until(() => page.text("#output").includes("SyntaxError"));
  assert.equal(page.isVisible("#steps"), false);
});

test("code and progress are there again after a reload", async () => {
  const page = await openPage("vector/push/");
  page.enter("#editor", "mine");
  const stored = { ...page.window.localStorage, "cs-study.solved.vector/push": "python" };

  const later = await openPage("vector/push/", stored);
  assert.equal(later.find("#editor").value, "mine");
  assert.equal(later.all("#sidebar a.solved").length, 1);

  later.click("#reset");
  assert.match(later.find("#editor").value, /TODO/);
});

test("a reset can be undone until the code changes", async () => {
  const page = await openPage("vector/push/");
  page.enter("#editor", "mine");
  page.click("#reset");
  page.click("#reset");
  assert.equal(page.find("#editor").value, "mine");
  page.click("#reset");
  page.enter("#editor", "new");
  assert.equal(page.text("#reset"), "Reset code");
});

test("the start page leads to the next section", async () => {
  const page = await openPage();
  assert.ok(page.isVisible("#home .how-to"));
  assert.match(page.find("#home .about a").href, /licenses\.txt$/);
  assert.equal(page.isVisible("#lesson"), false);
  assert.match(page.find("#home .next-step a").href, /getting_started\/hello_world\/$/);

  const later = await openPage("", { "cs-study.last": "vector/push", "cs-study.solved.vector/push": "python" });
  assert.match(later.text("#home .next-step"), /Continue: Vector › pop/);
  assert.match(later.text("#progress"), /^1 of \d+ sections solved in Python$/);
  await later.open("vector/pop");
  assert.ok(later.isVisible("#lesson"));
  assert.equal(later.isVisible("#home"), false);
  assert.match(later.text("#lesson-place"), /Vector › Section 2 of/);
  assert.deepEqual(
    later.all("#neighbors a").map((link) => link.getAttribute("href")),
    ["vector/push/", "vector/" + lessons.topics.find((topic) => topic.id === "vector").sections[2].id + "/"],
  );
});

test("questions about solved sections come back", async () => {
  const day = (distance) => {
    const date = new Date();
    date.setDate(date.getDate() + distance);
    return [date.getFullYear(), date.getMonth() + 1, date.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
  };
  const page = await openPage("", {
    "cs-study.solved.vector/push": "python",
    "cs-study.review.vector/push": "1," + day(0),
    "cs-study.solved.vector/pop": "rust",
    "cs-study.solved.vector/grow": "python",
    "cs-study.review.vector/grow": "0," + day(1),
  });
  // The right answer of a question is the first one in the bundle.
  const textOf = (html) => {
    const element = page.document.createElement("div");
    element.innerHTML = html;
    return element.textContent.trim();
  };
  const choose = (path, isRight) => {
    const right = textOf(sectionOf(path).questions[0].choicesHtml[0]);
    assert.ok(page.text(".review").includes(textOf(sectionOf(path).questions[0].questionHtml)));
    page.all(".choices button").find((button) => (button.textContent === right) === isRight).click();
  };

  assert.match(page.text(".review"), /2 questions/);
  page.button("Start the review").click();
  choose("vector/push", true);
  assert.match(page.text(".reaction"), /Right/);
  assert.ok(page.all(".choices button").every((button) => button.disabled));
  page.button("Next question").click();
  choose("vector/pop", false);
  assert.match(page.text(".reaction"), /Not quite/);
  assert.equal(page.all(".choices .wrong").length, 1);
  page.button("Next question").click();
  assert.match(page.text(".review h4"), /Once more/);
  choose("vector/pop", true);
  page.button("Finish").click();
  assert.match(page.text(".review"), /Vector › pop come back tomorrow/);
  assert.match(page.text(".review"), /nothing to review today.*come tomorrow/);
  assert.equal(page.window.localStorage.getItem("cs-study.review.vector/push"), "2," + day(14));
  assert.equal(page.window.localStorage.getItem("cs-study.review.vector/pop"), "0," + day(1));
});

test("sections are solved for each language", async () => {
  const page = await openPage("vector/push/", { "cs-study.solved.vector/pop": "python" });
  const classes = () => page.find('#sidebar a[href="vector/pop/"]').className;
  assert.equal(classes(), "solved");
  page.enter("#language", "rust", "change");
  assert.equal(classes(), "solved-otherwise");
  assert.match(page.text("#progress"), /^1 of \d+ sections solved in Python, 0 in Rust$/);
});

test("sections can be searched", async () => {
  const page = await openPage("vector/push/");
  const found = () => page.all("#sidebar a").filter((link) => link.closest("[hidden]") === null);
  const all = found().length;
  const open = () => page.all("#sidebar details[open]").length;
  page.enter("#sidebar input", "rotate LEFT");
  assert.ok(found().length > 0 && found().length < 5);
  assert.ok(found().some((link) => link.href.endsWith("/balanced_tree/rotate_left/")));
  page.enter("#sidebar input", "xyzzy");
  assert.equal(found().length, 0);
  assert.ok(page.isVisible("#sidebar .nothing"));
  page.enter("#sidebar input", "");
  assert.equal(found().length, all);
  assert.equal(open(), 1);
});

test("code and progress can move to another browser", async () => {
  const page = await openPage("vector/push/", { "cs-study.solved.vector/pop": "rust", "cs-study.token": "secret" });
  page.enter("#editor", "mine");
  const { createBackup } = await import("../src/backup.js");
  const backup = createBackup(new Date());
  assert.ok(!backup.includes("secret"));

  const other = await openPage("", { "cs-study.solved.vector/pop": "python" });
  const load = async (text) => {
    other.find("#home .message").textContent = "";
    const input = other.find("#home input[type=file]");
    Object.defineProperty(input, "files", { value: [new Blob([text])], configurable: true });
    input.dispatchEvent(new other.window.Event("change"));
    await other.until(() => other.text("#home .message") !== "");
    return other.text("#home .message");
  };
  assert.match(await load("{}"), /not saved by cs-study/);
  assert.match(await load(backup), /was loaded/);
  assert.equal(other.window.localStorage.getItem("cs-study.solved.vector/pop"), "python,rust");
  await other.open("vector/push");
  assert.equal(other.find("#editor").value, "mine");
  other.enter("#editor", "better");

  other.click(".site-header h1 a");
  await other.until(() => other.isVisible("#home"));
  other.window.confirm = () => false;
  assert.match(await load(backup), /Nothing was changed/);
  assert.equal(other.window.localStorage.getItem("cs-study.code.vector/push.python"), "better\n");
  other.window.confirm = () => true;
  await load(backup);
  assert.equal(other.window.localStorage.getItem("cs-study.code.vector/push.python"), "mine\n");
});

test("only programs without tests offer an input", async () => {
  const page = await openPage("getting_started/hello_world/");
  assert.equal(page.isVisible("#stdin"), true);
  await page.open("vector/push");
  assert.equal(page.isVisible("#stdin"), false);
});

test("hints appear one after the other, and then an answer", async () => {
  const page = await openPage("vector/pop/");
  const { hintsHtml } = sectionOf("vector/pop");
  for (let count = 0; count <= hintsHtml.length; count += 1) {
    assert.equal(page.all("#help .hint").length, count);
    page.click("#help button");
  }
  assert.match(page.text("#help .answer"), /return/);
  assert.equal(page.isVisible("#help button"), false);

  await page.open("vector/push");
  assert.equal(page.all("#help .hint").length, 0);
});

test("the animation can be moved to any step", async () => {
  const page = await openPage("vector/push/");
  const counter = () => page.text("#animation .step-counter");
  assert.match(counter(), /^1 \//);
  page.enter("#animation input[type=range]", "3");
  assert.match(counter(), /^4 \//);
  page.button("Step ▶").click();
  assert.match(counter(), /^5 \//);
  page.button("◀ Step").click();
  assert.match(counter(), /^4 \//);
});

test("measurements become a chart", async () => {
  const page = await openPage("tic_tac_toe/outcome_with_memory/");
  page.enter("#editor", sectionOf("tic_tac_toe/outcome_with_memory").answer.python);
  await page.run("#measure");
  assert.ok(page.isVisible("#chart svg"));
});

test("Rust can be read, but not run, without the local server", async () => {
  const page = await openPage("vector/push/");
  page.enter("#language", "rust", "change");
  assert.match(page.find("#editor").value, /fn push/);
  assert.ok(page.isVisible("#language-note"));
  assert.ok(page.find("#run").disabled);
});

test("SQL runs in the browser, and counts as solved in every language", async () => {
  const page = await openPage("sql/choose_rows/", { "cs-study.language": "rust" });
  assert.equal(page.find("#language").value, "sql");
  page.enter("#editor", "SELECT title FORM book;\n");
  await page.run("#run");
  assert.match(page.text("#output"), /near "book": syntax error/);
  assert.ok(page.all("#output .line-link").length > 0);
  page.enter("#editor", "SELECT title, pages FROM book WHERE pages >= 500;\n");
  await page.run("#run");
  assert.deepEqual(page.all("#output tr.wrong").map((row) => row.textContent), ["Five Hundred500"]);
  page.enter("#editor", sectionOf("sql/choose_rows").answer.sql);
  await page.run("#run");
  assert.ok(page.isVisible("#solved"));
  assert.match(page.text("#progress"), /1 in Rust/);
});

test("each section has its own address", async () => {
  const page = await openPage("vector/push/");
  const address = () => page.window.location.pathname;
  const title = (path) => sectionOf(path).title;
  page.click("#neighbors a:last-of-type");
  assert.equal(address(), "/vector/pop/");
  assert.equal(page.text("#lesson-title"), title("vector/pop"));
  page.click(".site-header h1 a");
  assert.equal(address(), "/");
  assert.ok(page.isVisible("#home"));

  page.window.history.back();
  await page.until(() => !page.isVisible("#home"));
  assert.equal(address(), "/vector/pop/");
  page.window.history.back();
  await page.until(() => page.text("#lesson-title") === title("vector/push"));
  page.window.history.forward();
  await page.until(() => page.text("#lesson-title") === title("vector/pop"));
});

test("links that the browser should follow itself", async () => {
  const page = await openPage("vector/push/");
  /** Whether the page has changed the address itself. */
  const isHandled = (link, options = {}) => {
    const before = page.window.location.href;
    // jsdom cannot follow links.
    page.window.addEventListener("click", (event) => event.preventDefault(), { once: true });
    link.dispatchEvent(new page.window.MouseEvent("click", { bubbles: true, cancelable: true, ...options }));
    return page.window.location.href !== before;
  };
  const link = page.find('#sidebar a[href="vector/pop/"]');
  assert.equal(isHandled(link, { ctrlKey: true }), false);
  assert.equal(isHandled(link, { metaKey: true }), false);
  assert.equal(isHandled(link), true);
  page.click(".site-header h1 a");
  assert.equal(isHandled(page.find("#home .about a")), false);
});

test("other addresses lead to a section, too", async () => {
  const pathOf = async (address) => {
    const page = await openPage(address);
    return page.window.location.href.replace("http://localhost/", "");
  };
  // As the addresses looked at first.
  assert.equal(await pathOf("#section=vector/push"), "vector/push/");
  assert.equal(await pathOf("vector/"), "vector/" + lessons.topics.find((topic) => topic.id === "vector").sections[0].id + "/");
  assert.equal(await pathOf("vector/push"), "vector/push");
  assert.equal(await pathOf("#section=vector/nothing"), "");
  // Sections that have another name now.
  assert.equal(await pathOf("cost/growth/"), "cost/waiting_time/");
  assert.equal(await pathOf("#section=cost/growth"), "cost/waiting_time/");
  assert.equal(await pathOf("#section=vector/pop&token=secret"), "vector/pop/");
});

test("links in the content lead to sections that exist", () => {
  const paths = lessons.topics.flatMap((topic) => topic.sections.map((section) => topic.id + "/" + section.id + "/"));
  const links = lessons.topics
    .flatMap((topic) => topic.sections)
    .flatMap((section) => [section.descriptionHtml, ...section.hintsHtml])
    .flatMap((html) => [...html.matchAll(/href="([^"]*)"/g)].map((match) => match[1]))
    .filter((address) => !address.startsWith("https://"));
  assert.ok(links.length > 0);
  for (const link of links) {
    assert.ok(paths.includes(link), "there is no section " + link);
  }
});
