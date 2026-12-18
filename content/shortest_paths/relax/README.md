Nearly all algorithms for shortest ways keep a list with the **best distance found so far** for each
node. At first, only the distance of the start is known: it is 0. Then they improve the list step by
step, always with the same question:

*I know a way to node a, and there is an edge from a to b. Is it better to go to b through a than the
best way to b that I know?*

```text
distances so far     0: 0,   1: 4,   2: 1

edge from 2 to 1 with weight 2
the way to 1 through 2 has the length 1 + 2 = 3
3 is less than 4, so the new distance of 1 is 3
```

This is called **relaxing** the edge.

### Your task

Write `relax` (`_relax` in Python). It changes `distances` if the way through `source` is shorter,
and returns whether it was.

A distance is `None` if no way is known yet:

- If there is no way to `source`, the edge does not help.
- If there is no way to the target of the edge, any way is an improvement.

### Cost

O(1). The algorithms of the next sections differ only in the *order* in which they relax the edges,
and how often.
