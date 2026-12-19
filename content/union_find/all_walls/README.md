In the chapter Maze, you find the way through a maze. Now you build one, and union-find is all you
need.

### Model

A maze is a grid of **cells**. At first, every cell is closed: there is a wall between each two
neighbors. Then some of the walls are removed. The cells are numbered row by row, so a cell is a
single number:

```text
+---+---+---+
| 0 | 1 | 2 |        width 3, height 2
+---+---+---+
| 3 | 4 | 5 |        the cell in column x and row y has the number y * width + x
+---+---+---+
```

A **wall** is described by the two cells that it separates. This maze has seven of them: (0, 1), (0,
3), (1, 2), (1, 4), (2, 5), (3, 4) and (4, 5). The outer walls do not count, because they always
stay.

### Your task

Write `all_walls`. It returns the list of all walls between two cells. The smaller number comes
first in each pair. The order of the walls does not matter.
