Now the list of words becomes a tree. This is called **parsing**. The trick is to describe the input
with a few rules, and to write one function for each rule:

```text
sum       one or more products, with + or - between them
product   one or more factors, with * or / between them
factor    a number, a name, or a sum in brackets
```

In `2 * (3 + 4) + 5`, the sum consists of the products `2 * (3 + 4)` and `5`. The first product has
the factors `2` and `(3 + 4)`. The second factor contains a whole sum again, so the rules are
recursive.

Each function takes away the words that belong to its rule from the **front** of the list, and
returns a tree. What is left is for others.

### Your task

Write `parse_factor`. Take the first word from the list, and look at it:

- If it is a number, return a `Number` node.
- If it is a name, return a `Name` node.
- If it is `(`, then a sum follows. Call `parse_sum`, which is provided. After that, the next word
  must be `)`. Take it from the list, and return the tree of the sum.
- Everything else is a mistake in the input, and so is an empty list. In Python, raise a
  `ValueError` with a short explanation, in Rust return an `Err` with one.

In Python, `words.pop(0)` takes the first word, and `float(word)` turns it into a number. In Rust,
use `words.pop_front()` and `word.parse()`.
