/** Explains error messages that beginners often see, in simple words. */

/** Parts of messages, and what they mean. The first one that fits is used. `Code` is in backquotes. */
const EXPLANATIONS: ReadonlyArray<readonly [pattern: RegExp, explanation: string]> = [
  // Python
  [
    /^RecursionError/,
    "A function has called itself again and again. Is there a case in which it returns without a call, and does each call come closer to that case? If so, there are too many calls: Python allows about 1000 of them inside each other.",
  ],
  [
    /^IndentationError: expected an indented block/,
    "After a line that ends with `:`, Python needs at least one line that is indented further. Write `pass` if there is nothing to do yet.",
  ],
  [/^(IndentationError|TabError)/, "All lines of a block have to begin in the same column, below each other."],
  [
    /^UnboundLocalError/,
    "This function gives the variable a value, but not on the way that the program has taken to this line.",
  ],
  [
    /^NameError/,
    "There is no variable or function with this name here. Is it spelled correctly? Fields and methods of an object need `self.` in front.",
  ],
  [
    /NoneType/,
    "A value is `None` here, although the line needs something else. A variable may never have got a value, or a function may have ended without `return`.",
  ],
  [
    /^AttributeError: '\w+' object has no attribute/,
    "The object has no field or method with this name. Is it spelled correctly, also with the `_` at the beginning?",
  ],
  [
    /^TypeError: .*takes \d+ positional arguments? but \d+ (was|were) given/,
    "The call passes more values than the function has parameters. Methods need `self` as their first parameter.",
  ],
  [/^IndexError: list index out of range/, "The last index of a list is one less than its length."],
  [/^ZeroDivisionError/, "The number after `/`, `//` or `%` is 0. Does this happen when something is empty?"],
  // SQL
  [/^near ".*": syntax error/, "The database does not understand the statement from here on. Often something before this word is wrong: a missing comma, a comma too many, or the parts are not in the order `SELECT`, `FROM`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`."],
  [/^incomplete input/, "Something is missing at the end. Is there a bracket or a quote that was never closed?"],
  [/^no such column/, "No table after `FROM` has a column with this name. Is it spelled correctly? Texts need single quotes: `'Rome'`."],
  [/^no such table/, "There is no table with this name. Unfold the code above yours to see the tables."],
  [/^ambiguous column name/, "More than one of the tables has a column with this name. Write the table in front: `book.id`."],
  [/^misuse of aggregate/, "`WHERE` looks at single rows, before there are groups. A condition on `COUNT` or `SUM` belongs into `HAVING`."],
  [/^SELECTs to the left and right of/, "Both queries must return the same number of columns."],
  [/^(UNIQUE|FOREIGN KEY|CHECK|NOT NULL) constraint failed/, "A rule of the tables forbids this change."],
  // Rust: errors of the compiler
  [
    /^error\[E0382\]/,
    "The value was moved to another place before, and a value has only one owner. Lend it with `&` instead, or take it out of an `Option` with `take()`.",
  ],
  [
    /^error\[E0(499|502|505|506)\]/,
    "While something is borrowed, it cannot be changed or borrowed with `&mut` a second time. Finish the first use before the next one begins: for example, copy a number into a variable first.",
  ],
  [
    /^error\[E0507\]/,
    "You cannot move a value out of something that is only borrowed. `take()` moves it out of an `Option` and leaves `None`, and `std::mem::replace` leaves another value.",
  ],
  [
    /^error\[E0308\]/,
    "Compare the two types in the message. If one of them is `()`, a block returns nothing: its last line must be the result, without a semicolon.",
  ],
  [/^error\[E0425\]/, "There is no variable or function with this name here. Fields and methods need `self.` in front."],
  [/^error\[E0(384|596|594)\]/, "Only what is declared with `mut` can change: `let mut x`, or `&mut self` for the fields of an object."],
  [/^error\[E0(515|597|716)\]/, "The value is gone at the end of the function or block, so no reference to it can stay. Return the value itself."],
  [
    /^error\[E0277\].* cannot be indexed by/,
    "Indices have the type `usize`. Convert other numbers with `as usize`.",
  ],
  [/^error\[E0(369|277)\]/, "The type does not have this ability. For `T`, only the abilities after its name can be used, as in `T: Ord`."],
  [/^error: expected `;`/, "A statement ends with a semicolon. Only the result at the end of a block has none."],
  // Rust: errors of the running program
  [
    /attempt to subtract with overflow/,
    "The result would be less than 0, but `usize` has no negative numbers. Compare the numbers before you subtract.",
  ],
  [
    /called `Option::(unwrap|expect)\(\)` on a `None` value/,
    "`unwrap()` needs a `Some`, but this is `None`. Use `if let` or `match` if both can happen.",
  ],
  [
    /^index out of bounds/,
    "The last index is one less than the length.",
  ],
  [
    /has overflowed its stack/,
    "A function has called itself again and again. Is there a case in which it returns without a call, and does each call come closer to that case?",
  ],
];

/** Returns an explanation of an error message, or null. Code in it is in backquotes. */
export function explain(message: string): string | null {
  return EXPLANATIONS.find(([pattern]) => pattern.test(message))?.[1] ?? null;
}
