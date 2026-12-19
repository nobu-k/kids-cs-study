A good maze has exactly one way between any two cells. So:

- All cells must be connected. Otherwise, there are places that nobody can reach.
- There must be no circle. Otherwise, there would be two ways to the same cell.

You know these two conditions from the section `spanning_tree`: the opened walls have to be a
spanning tree of the grid. This time there are no prices. If you look at the walls in a *random*
order, you get a random maze.

### Algorithm

Go through the walls. If the two cells are in different groups, open the wall and unite the groups.
If they are in the same group already, there is a way between them, so the wall has to stay.

```text
+---+---+---+
| 0   1 | 2 |      0 and 1 are one group, and so are 2 and 5.
+---+---+   +      The wall between 1 and 4 may be opened.
| 3 | 4 | 5 |      After that, the one between 4 and 5 may be opened, too.
+---+---+---+
```

### Your task

Write `open_walls`. It gets the number of cells and the walls, which are in a random order already.
It returns the walls that are opened, in the same order.
