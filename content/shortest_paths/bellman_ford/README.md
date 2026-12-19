Can a weight be negative? A road cannot have a negative length. But if the weights are costs, some
edges may bring money *in*, for example when an electric car charges its battery on the way
downhill.

```text
            2
      0 ---------> 1        the direct way to 1:    2
      |         /^          the way through 2:      3 - 2 = 1
    3 |   -2  /
      |     /
      v   /
      2
```

Dijkstra's algorithm takes the 1 first, because it seems to be nearer than the 2, and goes on from
there with a distance that is not final. Depending on how it is written, the result is wrong, or it
has to repeat a lot of work. The reason is that a way can get *shorter* when it goes on.

The **Bellman-Ford algorithm** does not try to be clever about the order. It relaxes all edges of
the graph, then all of them again, and so on. How often is that necessary? After the first round,
all shortest ways with one edge have been found, after the second round those with two edges, and so
on. A shortest way visits no node twice. So with n nodes it has at most n - 1 edges, and **n - 1
rounds** are enough.

### Your task

Write `bellman_ford`. It returns a list with the distance of each node from the start, or `None` for
nodes that cannot be reached. Do not use more than n - 1 rounds; the next section relies on that.

`relax` (`_relax` in Python) already knows what to do if a node has not been reached yet.

### Cost

O(n * e) for n nodes and e edges. This is much slower than Dijkstra's algorithm, so use it only if
there are negative weights. You can stop earlier if a round has not improved anything.

Press **Measure** to compare both algorithms. The graphs there have no negative weights.
