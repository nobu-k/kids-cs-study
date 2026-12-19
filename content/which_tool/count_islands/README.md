### The problem

This is a map of the sea. `#` is land, and `.` is water:

```text
##...#
#...##
...#..
.#.#..
```

Two cells with land belong to the same island if they are side by side, horizontally or vertically.
Cells that touch only at a corner do not. So there are 4 islands here.

### Your task

Write `count_islands`. It gets the rows of the map and returns the number of islands. The map has been read
already: `land` is a set with the column and the row of each cell with land.

Islands can be large, and they can have any shape. The last test has one with a very long coast.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

A **search in a graph**, as in `components` of the topic Graph search. It does not matter whether it
goes deep first (with a stack) or wide first (with a queue), since every cell of the island has to be
visited anyway. **Union-find** works, too: unite neighbors with land, and count the groups.

Painting programs use the same idea when you fill an area with a color.

</details>
