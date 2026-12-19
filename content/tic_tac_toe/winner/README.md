You write a computer player for tic-tac-toe. Who has three in a row, a column or a diagonal wins:

```text
X . .       X . .       X . X       X O X       X O X
. . .  -->  . O .  -->  . O .  -->  . O .  -->  . O .  -->  ...
. . .       . . .       . . .       . . .       . X .
```

### The plan

Three questions come before the code:

1. **Model:** A node is a board, and an edge is a move. All games together form a **tree** with the
   empty board as its root.
2. **Data structure:** The tree is calculated, not stored. Later, a *hash map* remembers results.
3. **Algorithm:** Go back from the finished games to the root. X takes the best result for X, and O
   the best one for O. This is called **minimax**.

### Data structure

The board is a list of nine cells, row after row. An empty cell is a `.`:

```text
X O .
. O .   --->   "XO..O..X."          cells:  0 1 2
. X .                                       3 4 5
                                            6 7 8
```

It is a string in Python, and an array of characters in Rust.

### Your task

Write `winner`. It returns the sign of the player who has a complete line, `"X"` or `"O"` (in Rust,
the characters `'X'` and `'O'`), or `None` if nobody has.

`LINES` has the cells of the eight lines. Three empty cells in a line do not win.
