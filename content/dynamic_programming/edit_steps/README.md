Programs like Git show which lines of a file have changed. They solve the same problem, only with
lines instead of letters. Now you write the last part: the list of changes.

### Algorithm

Walk back through the table, from the last entry to the first one. At each place, ask which of the
rules could have produced the entry, in this order:

1. If the two letters are equal, they were **kept**. Go diagonally up.
2. If the entry diagonally above is exactly 1 less, the letter was **replaced**. Go there.
3. If the entry above is exactly 1 less, the letter of `a` was **deleted**. Go there.
4. Otherwise, the letter of `b` was **inserted**. Go to the left.

```text
            l   a   n   e
       [0]  1   2   3   4
    p  [1]  1   2   3   4        delete p
    l   2  [1]  2   3   4        keep l
    a   3   2  [1]  2   3        keep a
    n   4   3   2  [1] [2]       keep n, insert e
```

### Your task

Write `edit_steps`. It returns the changes in the order of the words, as texts: `"keep l"`,
`"replace h by m"`, `"delete p"` and `"insert e"`.

In the first row there is no letter of `a` left, so only rule 4 is possible. In the first column,
only rule 3 is possible. Take care that your program does not look outside the table.
