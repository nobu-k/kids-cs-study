All parts of the graph are ready: the nodes are boards, `next_boards` knows the edges, and
`estimate` knows roughly how far it is.

### Algorithm

The search works as in the topic about shortest paths. It takes the board with the smallest sum from
a heap:

```text
moves from the start  +  estimate to the solution
```

Then it looks at the next boards. If a board is new, or if it has been reached with fewer moves than
before, the search stores it and puts it into the heap. It stops when the solved board is taken out.

### Data structure

You need three things:

- A **heap** with pairs of the sum and the board. `MinHeap` is provided.
- A **hash map** with the number of moves for each board that was found.
- A **hash map** with the *previous* board for each board that was found, as in the maze. For the
  start, it is `None`.

### Your task

Write `explore`. It returns the hash map with the previous boards. The solved board can be reached
from the start; the next section makes sure of that.

### Is it worth it?

One of the tests has a board that needs 20 moves. Breadth-first search finds 74,203 boards on the
way to the solution. With A\*, it is about 200. The test fails if your search finds more than 5,000.
