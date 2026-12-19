With weights, the node that was found first is not always the nearest one. So **Dijkstra's
algorithm** uses a **priority queue**, which hands out the node with the *smallest distance* first:

1. Take the nearest node that has not been handled yet.
2. Relax all its edges. If the distance of a neighbor improves, put it into the priority queue.

```text
            4
      0 ---------> 1        taken     relaxed edges          distances
      |         /^ |                                         0  -  -  -
    1 |     2 /    | 5      0 (0)     1: 4,  2: 1            0  4  1  -
      |     /      |        2 (1)     1: 1 + 2,  3: 1 + 8    0  3  1  9
      v   /        v        1 (3)     3: 3 + 5               0  3  1  8
      2 ---------> 3        3 (8)                            0  3  1  8
            8
```

When a node is taken, its distance is final: any other way to it leads through a node that is at
least as far away. This is true only if no weight is **negative**.

### Your task

Write `dijkstra`. It returns a list with the distance of each node from the start, or `None` for
nodes that cannot be reached. The beginning is provided.

`MinHeap` contains pairs of distance and node, so the smallest distance comes out first. `relax`
(`_relax` in Python) tells you whether a distance has improved.

When a distance improves, the old pair stays in the heap. So ignore a pair whose distance is greater
than the one in the list: it is outdated.

### Cost

O(e * log e) for e edges: each edge puts at most one pair into the heap.

### Where it is used

In navigation systems, and in the internet: many routers use it to find out where to send the data.
