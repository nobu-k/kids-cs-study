Fill the empty cells so that every row, every column and every box of 3 x 3 cells contains each of
the digits 1 to 9 once:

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

Before you write code for a puzzle, answer three questions:

1. **Model:** What is a solution? Every empty cell gets a digit, and no digit may be twice in a row,
   column or box. So we have to make a *series of decisions* that must fit together.
2. **Data structure:** The puzzle is a table with 9 x 9 numbers. To find out which digits are still
   possible in a cell, a *set* is useful.
3. **Algorithm:** Make the first decision, then the next one, and so on. If you get stuck, take the
   last decision back and try another one. This is called **backtracking**. It is a depth-first
   search: a node is a partly filled puzzle, and an edge is a digit that you write into a cell.

Each section solves one small part, and the last one puts the parts together. You do not need your
own code from the earlier sections: answers to them are provided. They are folded, so you can try it
yourself first.

### Your task

Write `parse_sudoku`. It gets the puzzle as a text with nine lines. An empty cell is a `.` in the
text. Return a list of nine rows, each with nine **numbers**, so that `grid[row][column]` is the
digit at this position. An empty cell is 0.

Be careful: the character `"5"` is not the number 5.
