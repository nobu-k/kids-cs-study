In this chapter, you write a program that finds the shortest way through a maze. Here is a small
one. `S` is the start, `G` is the goal, and `#` is a wall:

```text
#######          #######
#S  # #          #S..# #
# # # #          # #.# #
# #   #   --->   # #...#
# ###G#          # ###G#
#######          #######
```

### The plan

Three questions come before the code of a puzzle:

1. **Model:** Every free cell is a *node*, and neighbors are connected by an *edge*. So a maze is a
   **graph**, and a way out is a path in it.
2. **Data structure:** A table of characters for the map, a *queue* with the cells to visit, and a
   *hash map* that remembers how each cell was reached.
3. **Algorithm:** All steps have the same length, and we want as few as possible. That is what
   **breadth-first search** does.

Each section solves one small part.

### Your task

Write `parse_maze`. It gets the map as text and returns a list of rows. Each row is a list of
characters, so that `maze[row][column]` is the character at this position. Rows and columns are
counted from 0, and row 0 is at the top.

```text
"#S#\n# G"   --->   [['#', 'S', '#'], ['#', ' ', 'G']]
```
