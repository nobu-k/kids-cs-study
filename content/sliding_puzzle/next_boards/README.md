### Model

It seems that there are many kinds of moves: slide the 1 down, the 2 to the left, and so on. Look at
it from the other side: it is always the **gap** that moves, by one place up, down, left or right.
So there are four possible moves at most.

```text
             8 1 3
             4   2
             7 6 5
     /      |     |      \
8   3   8 1 3   8 1 3   8 1 3
4 1 2   4 6 2     4 2   4 2
7 6 5   7   5   7 6 5   7 6 5
  up     down    left    right
```

The board is stored as one long list. If the gap is at the position p:

- Its row is p / 3 without the remainder, and its column is the remainder.
- One row up is p - 3, and one row down is p + 3.
- One column to the left is p - 1, and to the right p + 1.

Not every move is possible. In the first row, the gap cannot go up, and in the first column, it
cannot go left. Look at the position 3: the position 2 has the next smaller number, but it is at the
other end of the row above.

### Your task

Write `next_boards`. It returns a list with the boards after one move, in any order.

`swapped` from the last section is provided, and the function finds the gap with its row and column already.
