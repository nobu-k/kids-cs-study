The edit distance is the smallest number of letters that you have to insert, delete or replace to
turn one word into another. Here is its table for the typed word `lane` and `plan` from the
dictionary:

```text
            l   a   n   e       <- word
        0   1   2   3   4
    p   1   1   2   3   4
    l   2   1   2   3   4
    a   3   2   1   2   3
    n   4   3   2   1   2
```

Each row only depends on the row **above it** and on **one letter**. So you can calculate it as you
go through the letters of a word, and throw old rows away.

The row after `pla` is 3, 2, 1, 2, 3: the distances from `pla` to nothing, `l`, `la`, `lan`, and
`lane`.

### Your task

Write `next_row`. It gets a row, the next letter, and the word, and returns the row below. These are
the rules:

- The first entry is the first entry of the row above, plus 1.
- Entry j belongs to the letter j - 1 of the word. If it is **equal** to `letter`, take the entry
  diagonally above, `previous[j - 1]`.
- Otherwise take the smallest of these three, plus 1: diagonally above, directly above
  (`previous[j]`), and on the left (`row[j - 1]`).
