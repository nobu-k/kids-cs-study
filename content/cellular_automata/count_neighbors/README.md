In 1970, John Conway invented the **Game of Life**. Its cells live in a grid, and what happens to a cell depends on the
number of its living neighbors. Each cell has eight of them:

```text
. # .
# X #         the cell X has 4 living neighbors
. # .
```

Again, the opposite edges are connected. Who leaves the grid on the right comes back on the left.

### Your task

Write `count_neighbors`. The grid is a list of rows, and the cells are 0 or 1.
