Fill the empty cells so that every row, every column and every box contains each of the digits 1 to
9 once:

```text
5 3 . | . 7 . | . . .         5 3 4 | 6 7 8 | 9 1 2
6 . . | 1 9 5 | . . .         6 7 2 | 1 9 5 | 3 4 8
. 9 8 | . . . | . 6 .         1 9 8 | 3 4 2 | 5 6 7
------+-------+------         ------+-------+------
8 . . | . 6 . | . . 3         8 5 9 | 7 6 1 | 4 2 3
4 . . | 8 . 3 | . . 1   --->  4 2 6 | 8 5 3 | 7 9 1
7 . . | . 2 . | . . 6         7 1 3 | 9 2 4 | 8 5 6
------+-------+------         ------+-------+------
. 6 . | . . . | 2 8 .         9 6 1 | 5 3 7 | 2 8 4
. . . | 4 1 9 | . . 5         2 8 7 | 4 1 9 | 6 3 5
. . . | . 8 . | . 7 9         3 4 5 | 2 8 6 | 1 7 9
```

### The plan

Three questions come before the code:

1. **Model:** A solution is a *series of decisions* that fit together: a digit for each empty cell,
   and none twice in a row, column or box.
2. **Data structure:** A table with 9 x 9 numbers. A *set* tells which digits are still possible in
   a cell.
3. **Algorithm:** Make one decision after the other. If you get stuck, take the last one back and
   try another one. This is called **backtracking**.

### Your task

Write `parse_sudoku`. It gets the puzzle as a text with nine lines. An empty cell is a `.` in the
text. Return a list of nine rows, each with nine **numbers**, so that `grid[row][column]` is the
digit at this position. An empty cell is 0.

Be careful: the character `"5"` is not the number 5.
