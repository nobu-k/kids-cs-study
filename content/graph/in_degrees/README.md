How many edges lead *to* each node? This is called the **in-degree**. On a social network, it is the
number of followers:

```text
0 ---> 1 ---> 3        node        0  1  2  3  4
|      |      ^        in-degree   0  1  1  2  2
v      v      |
2 ---> 4 -----+
```

The lists of neighbors tell you directly where the edges of a node *lead*, but not which edges
*arrive* there. An arriving edge can be in any list. Searching all lists for each single node would
take a long time. It is better to go through all edges once and to count for all nodes at the same
time.

### Your task

Write `in_degrees`. It returns a list with the in-degree of each node.

### Cost

O(n + e) for n nodes and e edges. Nearly all algorithms of the next topics visit every edge once and
have this cost.
