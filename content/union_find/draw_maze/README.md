The maze exists as a list of opened walls. The chapter Maze wants to have a text, with `#` for a
wall and a space for a free place. `S` marks the start and `G` the goal.

```text
width 3, height 2, opened walls (0, 1), (1, 4), (3, 4), (2, 5), (4, 5)

#######
#S  # #          cells 0, 1 and 2
### # #
#    G#          cells 3, 4 and 5
#######
```

### Model

In the text, a wall is as thick as a cell. So the cell in column x and row y of the grid is at
column 2x + 1 and line 2y + 1 of the text. The character between two neighbors belongs to the wall
that separates them. That is why a text for 3 x 2 cells has 7 columns and 5 lines.

### Your task

Write `draw_maze`. It returns the lines of the text. Cell 0 is the start, and the last cell is the
goal.

A good plan is to begin with a picture in which everything is a wall. Then draw free places into it:
the cells first, then the opened walls.
