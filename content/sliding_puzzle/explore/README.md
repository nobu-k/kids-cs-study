Now the search itself. It is A\*, as in the topic about shortest paths. It takes the board with the smallest
sum from a heap:

```text
moves from the start  +  estimate to the solution
```

Then it looks at the next boards. If `improve` says that a board is new, or that this way is better, the board
goes into the heap with its sum. The search stops when the solved board is taken out.

### Your task

Write `explore`. It returns the hash map with the previous boards. The beginning is provided: the two hash maps
and the heap contain the start. `MinHeap` has pairs of the sum and the board.

The solved board can be reached from the start; the next section makes sure of that.

### Is it worth it?

One of the tests has a board that needs 20 moves. Breadth-first search finds 74,203 boards on the
way to the solution. With A\*, it is about 200. The test fails if your search finds more than 5,000.
