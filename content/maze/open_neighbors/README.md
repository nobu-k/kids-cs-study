A graph search asks the same question again and again: which nodes can be reached from this one?

### Data structure

In the topic about graphs, every node had a list of its neighbors. We could create such lists for
the maze, but it is not necessary. The neighbors can be **calculated** from the map whenever they
are needed. Such a graph is called *implicit*. Many puzzles are like that.

From the cell (row, column), there are four candidates:

```text
                     (row - 1, column)
                             |
(row, column - 1)  --  (row, column)  --  (row, column + 1)
                             |
                     (row + 1, column)
```

A candidate is a neighbor if it is *on the map* and *not a wall*.

### Your task

Write `open_neighbors`. It returns the positions of the free cells next to the given one, in any
order.

Not every maze has a wall around it, so check that a position is on the map before you read the
character. What would `maze[-1]` be in Python? In Rust, the type `usize` has no negative numbers,
and 0 - 1 ends the program with an error.
