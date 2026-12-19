Every painting program has a bucket: you click on a cell, and its whole area gets a new color, up to the border. This is a search, just
like in a maze:

```text
. . # . .               o o # . .
. . # . .     ->        o o # . .         click on the left side
. # . . .               o # . . .
# . . . .               # . . . .
```

### Your task

Write `fill_area`. It paints the area around `(x, y)`: all cells with the **same color** that can be reached over the four
neighbors.
