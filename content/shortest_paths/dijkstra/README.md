Breadth-first search visits the nodes in the order of their distance, and a queue is enough for
that. With weights, the node that was found first is not always the nearest one. So use a **priority
queue** instead, which hands out the node with the *smallest distance* first. That is the idea of
**Dijkstra's algorithm**:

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

When a node is taken, its distance is final. Any other way to it would have to go through a node
that is at least as far away, and from there it can only get longer. This is true only if no weight
is **negative**.

### Your task

Write `dijkstra`. It returns a list with the distance of each node from the start, or `None` for
nodes that cannot be reached. The beginning is provided: only the start has a distance, and it waits in
the heap.

`MinHeap` is the heap from the topic about binary heaps. It contains pairs of distance and node,
with the distance first: pairs are compared by their first part. `relax` (`_relax` in Python) tells
you whether the distance has improved.

When the distance of a node improves, its old pair is still in the heap. You do not have to remove
it. But when you take a pair whose distance is greater than the one in the list, it is outdated, and
you can ignore it.

### Cost

O(e * log e) for e edges: each edge puts at most one pair into the heap.

### Where it is used

In navigation systems, and in the internet: many routers use it to find out where to send the data.
