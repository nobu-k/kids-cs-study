The last section has found the digits that are **taken**. For the search, we need the opposite: the
digits that are still **possible**.

### Model

The possible digits are the choices that we have for this cell. Their number tells you a lot:

```text
taken  3, 5, 6, 7, 8, 9           --->   possible  1, 2, 4
taken  1, 2, 3, 4, 6, 7, 8, 9     --->   possible  5            no choice!
taken  1, 2, 3, 4, 5, 6, 7, 8, 9  --->   possible  (nothing)    dead end!
```

In the last case, the puzzle cannot be completed like this. One of the decisions before was wrong,
even if no rule has been broken yet.

### Your task

Write `candidates`. It returns the list of the digits from 1 to 9 that are not yet in the row, the
column or the box of an empty cell. Begin with the smallest one.

`digits_around` from the last section is provided.
