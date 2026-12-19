Programs like Git show which lines of a file have changed. They solve the same problem as the last section,
only with lines instead of letters. For that, they have to find out **which** changes lead to the distance.

The table knows that already. Look at an entry, and ask which rule has produced it:

1. If the two letters are equal, they were **kept**.
2. If the entry *diagonally above* is exactly 1 less, the letter was **replaced**.
3. If the entry *above* is exactly 1 less, the letter of `a` was **deleted**.
4. Otherwise, the letter of `b` was **inserted**.

```text
            l   a   n   e
        0   1   2   3   4
    p   1   1   2   3   4
    l   2   1   2   3   4
    a   3   2   1   2   3
    n   4   3   2   1  [2]       n and e are different. Diagonally above is 2, above is 3.
                                 So it was an insertion, from the 1 on the left.
```

### Your task

Write `last_step`. It returns `"keep"`, `"replace"`, `"delete"` or `"insert"` for the entry in row `i` and
column `j`.

In the first row there is no letter of `a` left, so only rule 4 is possible. In the first column,
only rule 3 is possible. Take care that your program does not look outside the table.
