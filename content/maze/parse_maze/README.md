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

You see the way at once, but a computer does not. Before you write code for a puzzle, answer three
questions:

1. **Model:** How can the puzzle be described with something that you know already? Here, every free
   cell is a *node*. Two free cells next to each other are connected by an *edge*. So a maze is a
   **graph**, and a way out is a path in this graph.
2. **Data structure:** What has to be stored? The map, as a table of characters. For the search, a
   *queue* with the cells to visit, and a *hash map* that remembers how each cell was reached.
3. **Algorithm:** What finds the answer? All steps have the same length, and we want as few as
   possible. That is what **breadth-first search** does.

Each section solves one small part, and the last one puts the parts together. You do not need your
own code from the earlier sections: answers to them are provided. They are folded, so you can try it
yourself first.

### Your task

Write `parse_maze`. It gets the map as text and returns a list of rows. Each row is a list of
characters, so that `maze[row][column]` is the character at this position. Rows and columns are
counted from 0, and row 0 is at the top.

```text
"#S#\n# G"   --->   [['#', 'S', '#'], ['#', ' ', 'G']]
```
