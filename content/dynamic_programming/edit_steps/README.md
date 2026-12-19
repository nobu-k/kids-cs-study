Now you can write the complete list of changes. Walk back through the table, from the last entry to the
first one. `last_step` says what happened at each place, and that tells you where to go next:

- `"keep"` and `"replace"` use a letter of both words. Go **diagonally up**.
- `"delete"` uses only a letter of `a`. Go **up**.
- `"insert"` uses only a letter of `b`. Go **to the left**.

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
`"replace h by m"`, `"delete p"` and `"insert e"`. The function `describe` is provided. It turns a step into
such a text.
