In this chapter, you write a computer player for tic-tac-toe. Two players take turns and put their
sign, X or O, into an empty cell. X begins. Who has three in a row, a column or a diagonal wins:

```text
X . .       X . .       X . X       X O X       X O X
. . .  -->  . O .  -->  . O .  -->  . O .  -->  . O .  -->  ...
. . .       . . .       . . .       . . .       . X .
```

This is not like the other puzzles. In a maze, the walls do not move. Here, there is an **opponent**
who wants the opposite of what you want.

### The plan

Before you write code for a puzzle, answer three questions:

1. **Model:** A node is a board, and an edge is a move. All games together form a **tree**: the
   empty board is the root, its children are the boards after the first move, and the leaves are the
   finished games.
2. **Data structure:** A board needs nine characters. The tree is not stored, because it can be
   calculated. Later, a *hash map* remembers the results, because the same boards appear again and
   again.
3. **Algorithm:** Look at the end of the game first. There, you can see who has won. Then go back
   from the leaves to the root: if it is X's turn, X takes the best result for X, and O takes the
   best one for O. This is called **minimax**.

Each section solves one small part, and the last one puts the parts together. You do not need your
own code from the earlier sections: answers to them are provided. They are folded, so you can try it
yourself first.

### Data structure

The board is a list of nine cells, row after row. An empty cell is a `.`:

```text
X O .
. O .   --->   "XO..O..X."          cells:  0 1 2
. X .                                       3 4 5
                                            6 7 8
```

In Python, it is a string, and in Rust an array of characters. Both can be keys of a hash map.

### Your task

Write `winner`. It returns the sign of the player who has a complete line, `"X"` or `"O"` (in Rust,
the characters `'X'` and `'O'`), or `None` if nobody has.

`LINES` has the cells of the eight lines. Three empty cells in a line do not win.
