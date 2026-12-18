To decide about a cell, look at the cells that it must not disagree with: 8 in the same row, 8 in
the same column, and 8 in the same box (some of them are the same).

### Data structure

We want to know *which* digits appear there. It does not matter how often, or where. That is what a
**set** is for: adding a digit that is already in it changes nothing. A set is a hash map that has
only keys.

```text
5 3 ? | . 7 . | . . .       row:       5, 3, 7
6 . . | 1 9 5 | . . .       column:    8
. 9 8 | . . . | . 6 .       box:       5, 3, 6, 9, 8
                            together:  3, 5, 6, 7, 8, 9
```

### The box

Row and column are easy. Where does the box of a cell begin? The rows 0, 1, 2 belong to the boxes
that begin in row 0, the rows 3, 4, 5 to those that begin in row 3, and 6, 7, 8 to those that begin
in row 6. So divide by 3 without the remainder, and multiply by 3 again:

```text
row              0  1  2  3  4  5  6  7  8
row / 3          0  0  0  1  1  1  2  2  2
row / 3 * 3      0  0  0  3  3  3  6  6  6
```

It works in the same way for the columns. In Python, the division without remainder is `//`.

### Your task

Write `digits_around`. It returns the set of the digits in the row, the column and the box of an
empty cell. The 0 is not a digit, so it must not be in the set.
