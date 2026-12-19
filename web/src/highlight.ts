/** Colors for code: splits a program into tokens, good enough for Python, Rust and SQL. */
import { create } from "./dom.js";

export type TokenKind = "comment" | "string" | "number" | "keyword" | "function" | "type" | "";

export interface Token {
  /** What the text is; empty for names, operators and spaces. */
  kind: TokenKind;
  text: string;
}

interface Syntax {
  /** Matches one token at a time; the name of the group that matched tells its kind. */
  tokens: RegExp;
  keywords: ReadonlySet<string>;
  /** The keywords before the name of a new function. */
  functionKeyword: string;
  /** Whether capital letters in keywords do not matter. */
  ignoresCase?: boolean;
}

function words(text: string): ReadonlySet<string> {
  return new Set(text.split(" "));
}

const SYNTAXES: Record<string, Syntax> = {
  python: {
    tokens: new RegExp(
      [
        /(?<comment>#[^\n]*)/u,
        /(?<string>\b[fFrRbBuU]{1,2}(?=["'])(?:"""[^]*?(?:"""|$)|'''[^]*?(?:'''|$)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?)|"""[^]*?(?:"""|$)|'''[^]*?(?:'''|$)|"(?:\\.|[^"\\\n])*"?|'(?:\\.|[^'\\\n])*'?)/u,
        /(?<number>\b(?:0[xXbBoO][\da-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?))/u,
        // It is only a keyword in: type Name = ...
        /(?<keyword>\btype(?= [\p{L}_][\p{L}\d_]* =(?!=)))/u,
        /(?<word>[\p{L}_][\p{L}\d_]*)/u,
      ]
        .map((part) => part.source)
        .join("|"),
      "gu",
    ),
    keywords: words(
      "False None True and as assert break class continue def del elif else except finally for from global if " +
        "import in is lambda nonlocal not or pass raise return try while with yield",
    ),
    functionKeyword: "def",
  },
  rust: {
    tokens: new RegExp(
      [
        /(?<comment>\/\/[^\n]*|\/\*[^]*?(?:\*\/|$))/u,
        /(?<string>\bb?r(?<hashes>#*)"[^]*?(?:"\k<hashes>|$)|\bb(?=["'])(?:"(?:\\[^]|[^"\\])*"?|'(?:\\.|[^'\\\n])')|"(?:\\[^]|[^"\\])*"?|'(?:\\(?:x[\da-fA-F]{2}|u\{[^}\n]*\}|.)|[^'\\\n])')/u,
        /(?<type>'[\p{L}_][\p{L}\d_]*)/u,
        /(?<number>\b(?:0[xbo][\da-fA-F_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?)(?:[iuf](?:8|16|32|64|128|size))?)/u,
        /(?<function>[\p{L}_][\p{L}\d_]*!(?!=))/u,
        /(?<word>[\p{L}_][\p{L}\d_]*)/u,
      ]
        .map((part) => part.source)
        .join("|"),
      "gu",
    ),
    keywords: words(
      "as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod " +
        "move mut pub ref return self static struct super trait true type unsafe use where while",
    ),
    functionKeyword: "fn",
  },
  sql: {
    tokens: new RegExp(
      [
        /(?<comment>--[^\n]*|\/\*[^]*?(?:\*\/|$))/u,
        /(?<string>'(?:''|[^'\n])*'?)/u,
        /(?<number>\b\d+(?:\.\d+)?)/u,
        /(?<function>\b(?:avg|coalesce|count|dense_rank|lag|lead|length|lower|max|min|rank|round|row_number|sum|total|upper|julianday|date|strftime|substr)(?=\s*\())/iu,
        /(?<word>[\p{L}_][\p{L}\d_]*)/u,
      ]
        .map((part) => part.source)
        .join("|"),
      "giu",
    ),
    keywords: words(
      "add all alter and as asc begin between by case cascade check column commit conflict create cross current default delete " +
        "desc distinct do drop each else end except exists explain filter following foreign from full glob group having if " +
        "in index inner insert integer intersect into is join key left like limit not null nulls offset on or order " +
        "outer over partition plan preceding primary query real recursive references returning right rollback row rows " +
        "select set strict table text then transaction trigger unbounded union unique update using values view when " +
        "where window with",
    ),
    functionKeyword: "function",
    ignoresCase: true,
  },
};

/** Splits `code` into tokens. Their texts together are exactly `code`. */
export function tokenize(code: string, language: string): Token[] {
  const syntax = SYNTAXES[language];
  if (syntax === undefined) {
    return code === "" ? [] : [{ kind: "", text: code }];
  }
  const tokens: Token[] = [];
  const add = (kind: TokenKind, text: string): void => {
    const last = tokens[tokens.length - 1];
    if (text === "") {
      return;
    }
    if (last !== undefined && last.kind === kind) {
      last.text += text;
    } else {
      tokens.push({ kind, text });
    }
  };
  let end = 0;
  let previousWord = "";
  for (const match of code.matchAll(syntax.tokens)) {
    add("", code.slice(end, match.index));
    const text = match[0];
    end = match.index + text.length;
    const groups = match.groups ?? {};
    if (groups["word"] !== undefined) {
      add(wordKind(text, previousWord, syntax), text);
      previousWord = text;
    } else {
      const kinds: TokenKind[] = ["comment", "string", "number", "keyword", "function", "type"];
      add(kinds.find((kind) => groups[kind] !== undefined) ?? "", text);
    }
  }
  add("", code.slice(end));
  return tokens;
}

function wordKind(word: string, previous: string, syntax: Syntax): TokenKind {
  if (syntax.keywords.has(syntax.ignoresCase === true ? word.toLowerCase() : word)) {
    return "keyword";
  }
  if (previous === syntax.functionKeyword) {
    return "function";
  }
  // By convention, only types and constants start with a capital letter.
  return /^\p{Lu}/u.test(word) && /\p{Ll}/u.test(word) ? "type" : "";
}

/** The code as nodes, to be put into an element for code. */
export function highlighted(code: string, language: string): Node[] {
  return tokenize(code, language).map(({ kind, text }) =>
    kind === "" ? document.createTextNode(text) : create("span", "token-" + kind, text),
  );
}
