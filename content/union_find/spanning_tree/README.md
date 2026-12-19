Some houses should get fast internet. For each possible cable, you know the price. Every house must
be connected to every other one, directly or through other houses. Which cables do you buy to pay as
little as possible?

```text
        4
   0 ------- 1             buy   1 - 2   for 1
   |       / |                   0 - 2   for 2
 2 |   1 /   | 5                 1 - 3   for 5
   |   /     |
   2 ------- 3             total         8
        8
```

The result never has a circle. If it had one, you could leave out one of its cables and everything
would still be connected. A choice of edges that connects everything without a circle is called a
**spanning tree**.

### Algorithm

Be greedy: look at the cables from the cheapest to the most expensive one. Buy a cable if it
connects two houses that are not connected yet. Otherwise it would close a circle, so leave it out.

This is **Kruskal's algorithm**. It is remarkable that such a simple strategy always finds the
cheapest solution. In most problems, taking the best looking choice at every moment leads to a bad
result.

### Your task

Write `spanning_tree`. Each edge is a tuple `(price, a, b)`. Return a list of the chosen edges, from
the cheapest to the most expensive one. The nodes are numbered from 0 to `node_count - 1`.

`union` tells you everything you need to know: it returns whether the two groups were different.
