All parts of the graph are ready: the nodes are boards, `next_boards` knows the edges, and `estimate` knows
roughly how far it is. The search of the next section has to remember two things about each board that it has
found:

- `moves`: a hash map with the **number of moves** from the start
- `previous`: a hash map with the **board before** it, as in the maze

The search can find a board several times, on different ways. Only the way with the fewest moves counts:

```text
start  ->  ...  ->  A  ->  X       X is found with 5 moves
start  ->  ...  ->  B  ->  X       X is found again, with 3 moves:  this way is better
```

This is the same idea as `relax` in the topic about shortest paths.

### Your task

Write `improve`. The board `neighbor` can be reached from `board` with one move. If it is new, or if this way
needs fewer moves than before, store that in both maps, and return `True`. Otherwise, change nothing and
return `False`.
