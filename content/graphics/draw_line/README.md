Between two points, there are usually no dots exactly on the line. So take those that are closest to it:

```text
from (0, 0) to (6, 2)

# # . . . . .
. . # # # . .
. . . . . # #
```

Go from one point to the other in small, equal steps. After each step, **round** the position and color this cell.

### Your task

Write `draw_line`. It colors the cells from `(x0, y0)` to `(x1, y1)`, including both ends.

The first test draws many lines.
