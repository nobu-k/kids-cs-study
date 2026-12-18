### Model

A move turns one board into another. So the possible moves of a board are its **children** in the
game tree:

```text
                 X O X
                 O X .             O's turn
                 . . .
            /      |      \
      X O X      X O X      X O X
      O X O      O X .      O X .          ...
      . . .      O . .      . O .
```

The tree becomes wide, but not deep: there are at most nine moves in a game.

### Your task

Write `next_boards`. It returns a list with one board for each empty cell, in the order of the
cells. In this cell is the sign of the player whose turn it is.

`next_player` from the last section is provided. Do not check whether somebody has won: the next
section does that.

In Python, strings cannot be changed. Build a new one from three parts: the cells before, the sign,
and the cells after. In Rust, an array is copied when you assign it to another variable.
