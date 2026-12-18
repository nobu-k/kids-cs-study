Eight tiles lie in a frame with nine places. You can slide a tile into the gap if it is next to it.
Put the tiles into the right order:

```text
8 1 3          1 2 3
4   2   --->   4 5 6
7 6 5          7 8
```

### The plan

Before you write code for a puzzle, answer three questions:

1. **Model:** What are the nodes of the graph? Not the tiles, and not the places. A node is a
   **whole board**, i.e. one situation of the puzzle. Each move leads from one board to another. The
   solution is a path from the given board to the solved one.
2. **Data structure:** There are 181,440 boards that can be reached, so do not store the graph.
   Calculate the next boards when they are needed. And because the search has to remember boards in
   a *hash map*, a board must be something that can be a **key**.
3. **Algorithm:** Breadth-first search would work, but it looks at tens of thousands of boards. You
   can *see* whether a board is nearly solved, so use this knowledge: **A\*** looks at the promising
   boards first.

Each section solves one small part, and the last one puts the parts together. You do not need your
own code from the earlier sections: answers to them are provided. They are folded, so you can try it
yourself first.

### Data structure

We store the nine places in one list, row after row, and write 0 for the gap:

```text
8 1 3
4   2   --->   8 1 3 4 0 2 7 6 5        position:  0 1 2
7 6 5                                              3 4 5
                                                   6 7 8
```

In Python, the board is a **tuple**. A list cannot be a key of a `dict`, because it could change
later. In Rust, it is an array, which is copied when it is assigned.

### Your task

Write `swapped`. It returns a **new** board in which the contents of two positions are exchanged.
The old board stays as it is: it is another node of the graph, and the search still needs it.
