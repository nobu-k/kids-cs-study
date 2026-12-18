Is there an edge from one node to another? All edges that begin at a node are in its own list, so no
other list has to be searched:

```text
0 ---> 1 ---> 3        node   neighbors
|      |      ^        0      1, 2
v      v      |        1      3, 4        has_edge(1, 4)   yes
2 ---> 4 -----+        2      4           has_edge(4, 1)   no
                       3                  has_edge(0, 3)   no
                       4      3
```

### Your task

Write `has_edge`. Mind the direction: an edge from 1 to 4 is not an edge from 4 to 1. It is also not
enough that there is a *way* from one node to the other: 0 and 3 are not connected directly.

### Cost

O(d), where d is the number of neighbors of the node, its **degree**. If you need this often and
nodes have many neighbors, a hash set per node is faster than a list.
