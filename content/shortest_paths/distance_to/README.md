`dijkstra` calculates the distances of *all* nodes. If you only want to know how far it is to a single
goal, most of this work is for nothing. The algorithm visits the nodes in the order of their distance.
So as soon as it arrives at the goal, it can **stop**.

```text
            4
      0 ---------> 1        taken from the heap     distances
      |         /^ |                                0  -  -  -
    1 |     2 /    | 5      0 (0)                   0  4  1  -     1 is found: 4
      |     /      |        2 (1)                   0  3  1  9     a better way to 1: 3
      v   /        v        1 (3)  is the goal      the answer is 3
      2 ---------> 3
            8
```

Be careful about the moment. When node 1 is *found* for the first time, its distance is 4, and that is
wrong. Only when it is **taken from the heap**, its distance is final.

### Your task

`distance_to` returns two things: the distance from the start to the goal (or `None`), and the nodes it has
visited, in this order. Dijkstra's algorithm is there already, but it does not stop. Add what is missing.

There is a small difference to `dijkstra`. A second list remembers which nodes have been visited, so that a
node that is taken again is ignored. You will need that in the next section.

### Cost

O(e * log e) for e edges at worst. If the goal is near, only a small part of the graph is visited.
