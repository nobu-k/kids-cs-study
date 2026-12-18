The search has to begin somewhere, so the program must know the position of `S`, and later the one
of `G`.

### Model

How do we name a cell? A **pair** of its row and its column is enough. The pair will also be the
name of the node in the graph. In the sample, `S` is at (1, 1) and `G` is at (4, 5):

```text
     0123456
   0 #######
   1 #S  # #
   2 # # # #
   3 # #   #
   4 # ###G#
   5 #######
```

Note that the row comes first, as in `maze[row][column]`. If you think of x and y, it is the other
way round: x is the column.

### Your task

Write `find_cell`. It returns the position of the given character as a pair (row, column), or `None`
if it is not on the map.

### Cost

O(n) for n cells. That is no problem, because it is done only twice.
