The distance says how long the shortest way is, but not which nodes are on it. To find out, remember
for each node from which **previous** node it was found:

```text
0 ---> 1 ---> 3        node        0     1  2  3  4
|      |      ^        previous    None  0  0  1  1
v      v      |
2 ---> 4 -----+
```

Each node knows only the last step of the way. But if you begin at the *goal* and go from there to
the previous node again and again, you get back to the start. For the way from 0 to 4, this gives 4,
1, 0. Turn it around, and you have the way: 0, 1, 4.

### Your task

Write `path`. The search itself is provided below it: `previous_nodes` (`_previous_nodes` in Python)
is breadth-first search, with the previous node stored instead of the distance.

- The way includes `start` and `goal`. If they are the same, it consists of only one node.
- If the goal cannot be reached, its previous node is `None`. But this is also true for the start.

### Cost

O(n + e) for the search, and then O(length of the way).

### Why not begin at the start?

You would have to know at each node which of its neighbors leads to the goal. The search finds many
ways that end somewhere else.
