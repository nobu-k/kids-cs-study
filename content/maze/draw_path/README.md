A list like (1, 1), (1, 2), (1, 3), ... is a correct answer, but nobody wants to read it. Draw it on
the map instead:

```text
#######
#S..# #
# #.# #
# #...#
# ###G#
#######
```

### Model

The program works with its own model of the puzzle: a graph, nodes, a path. People want to see the
maze. So the last step is often a translation in the other direction, the opposite of `parse_maze`.

### Your task

Write `draw_path`. It returns the map as text, with a `.` for each cell on the way. The characters
`S` and `G` at the ends of the way stay as they are. There is a line break between two rows, but
none after the last one.

The maze itself must **not** change: somebody might want to use it again. Make a copy first. Be
careful in Python: `list(maze)` creates a new list, but with the *same* rows in it.
