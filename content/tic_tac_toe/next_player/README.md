To know the possible moves, you must know whose turn it is.

### Model

We could store that together with the board. But then there are two things that must fit together,
and a program could easily forget to change one of them. Look at the board again: it tells you
already. X begins, and then they take turns. So before each move of X, both signs appear equally
often:

```text
.........     X: 0, O: 0     X's turn
X........     X: 1, O: 0     O's turn
X...O....     X: 1, O: 1     X's turn
X..XO....     X: 2, O: 1     O's turn
```

Do not store what you can calculate easily. This rule prevents many mistakes.

### Your task

Write `next_player`. It returns `"X"` or `"O"` (in Rust, the characters `'X'` and `'O'`).
