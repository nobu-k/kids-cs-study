Eight tiles lie in a frame with nine places. A tile next to the gap can slide into it. Put them into
the right order:

```text
8 1 3          1 2 3
4   2   --->   4 5 6
7 6 5          7 8
```

### The plan

Three questions come before the code:

1. **Model:** A node is a **whole board**, i.e. one situation of the puzzle, and an edge is a move.
   The solution is a path to the solved board.
2. **Data structure:** A *hash map* remembers the boards, so a board must be something that can be a
   **key**.
3. **Algorithm:** You can *see* whether a board is nearly solved. **A\*** uses this knowledge, and
   looks at the promising boards first.

### Data structure

We store the nine places in one list, row after row, and write 0 for the gap:

```text
8 1 3
4   2   --->   8 1 3 4 0 2 7 6 5        position:  0 1 2
7 6 5                                              3 4 5
                                                   6 7 8
```

In Python, the board is a **tuple**, because a list cannot be a key of a `dict`. In Rust, it is an
array.

### Your task

Write `swapped`. It returns a **new** board in which the contents of two positions are exchanged.
The old board stays as it is.
