// Tests the colors of code (web/src/highlight.ts).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { tokenize } from "../src/highlight.js";

const { topics } = JSON.parse(readFileSync(process.env.LESSONS, "utf8"));

/** The tokens that have a color, written as kind:text. */
function colored(code, language) {
  return tokenize(code, language)
    .filter(({ kind }) => kind !== "")
    .map(({ kind, text }) => kind + ":" + text);
}

test("Python", () => {
  assert.deepEqual(colored("def push(self, x1):  # add x", "python"), [
    "keyword:def",
    "function:push",
    "comment:# add x",
  ]);
  assert.deepEqual(colored("f'a{b}' + \"#\" + 1_000 + 2.5", "python"), [
    "string:f'a{b}'",
    'string:"#"',
    "number:1_000",
    "number:2.5",
  ]);
  assert.deepEqual(colored('"""a\n"b" # c""" in Node', "python"), ['string:"""a\n"b" # c"""', "keyword:in", "type:Node"]);
  assert.deepEqual(colored("x = 'unfinished\nif", "python"), ["string:'unfinished", "keyword:if"]);
  assert.deepEqual(colored("type Maze = list[str]; type(type)", "python"), ["keyword:type", "type:Maze"]);
});

test("Rust", () => {
  assert.deepEqual(colored("fn push(&mut self) -> Option<T> { // add", "rust"), [
    "keyword:fn",
    "function:push",
    "keyword:mut",
    "keyword:self",
    "type:Option",
    "comment:// add",
  ]);
  assert.deepEqual(colored("for i in 0..10usize", "rust"), ["keyword:for", "keyword:in", "number:0", "number:10usize"]);
  assert.deepEqual(colored("'a' '\\'' &'a str a != b println!(\"\\\"\")", "rust"), [
    "string:'a'",
    "string:'\\''",
    "type:'a",
    "function:println!",
    'string:"\\""',
  ]);
  assert.deepEqual(colored('r#"a"b"# 1', "rust"), ['string:r#"a"b"#', "number:1"]);
});

test("SQL", () => {
  assert.deepEqual(colored("Select name, COUNT(*) FROM t -- all", "sql"), ["keyword:Select", "function:COUNT", "keyword:FROM", "comment:-- all"]);
  assert.deepEqual(colored("WHERE a = 'it''s' AND b > 1.5", "sql"), ["keyword:WHERE", "string:'it''s'", "keyword:AND", "number:1.5"]);
});

test("no character of the course's programs is lost", () => {
  for (const section of topics.flatMap((topic) => topic.sections)) {
    for (const [language, program] of Object.entries(section.code)) {
      const code = program.map((segment) => segment.code).join("");
      const tokens = tokenize(code, language);
      assert.equal(tokens.map((token) => token.text).join(""), code, section.title);
      for (const { kind, text } of tokens) {
        // A string that does not end where it should covers the code after it.
        assert.ok(kind !== "string" || !/\b(def|fn) \w+\(/.test(text), section.title + ": " + text);
      }
    }
  }
});
