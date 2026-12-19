Can a weight be negative? If the weights are costs, some edges may bring money *in*, for example
when an electric car charges its battery on the way downhill.

```text
            2
      0 ---------> 1        the direct way to 1:    2
      |         /^          the way through 2:      3 - 2 = 1
    3 |   -2  /
      |     /
      v   /
      2
```

Dijkstra's algorithm takes the 1 first, and goes on with a distance that is not final.

The **Bellman-Ford algorithm** relaxes all edges of the graph, then all of them again, and so on.
After the first round, all shortest ways with one edge have been found, after the second round those
with two edges. A shortest way visits no node twice, so **n - 1 rounds** are enough for n nodes.

### Your task

Write `bellman_ford`. It returns a list with the distance of each node from the start, or `None` for
nodes that cannot be reached. Do not use more than n - 1 rounds; the next section relies on that.

`relax` (`_relax` in Python) already knows what to do if a node has not been reached yet.

### Cost

O(n * e) for n nodes and e edges. This is much slower than Dijkstra's algorithm, so use it only if
there are negative weights. You can stop earlier if a round has not improved anything.

Press **Measure** to compare both algorithms. The graphs there have no negative weights.
