A graph can consist of several parts that are not connected, such as groups of friends who do not
know each other, or islands without a bridge. Such a part is called a **connected component**:

```text
0 ----- 1        3 ----- 4        6
|     /                /
|   /                /
| /                /
2                5

node         0  1  2  3  4  5  6
component    0  0  0  1  1  1  2
```

A single search finds only the component of the node where it starts. So go through all nodes.
Whenever you get to one that has not been visited yet, it belongs to a new component. Start a search
there to find all the others that belong to it.

### Your task

Write `components`. It returns a list with the number of the component of each node. The component
of node 0 has the number 0. The others are numbered in the order in which you find them when you go
through the nodes.

Every edge of the graph leads in both directions.

`visit` (`_visit` in Python) from the section about `depth_first` helps you: it visits everything
that can be reached from a node, marks it in `visited`, and adds it to a list. If you use the same
`visited` for all searches, no node is visited twice.

### Cost

O(n + e) for n nodes and e edges, although there can be many searches. Together they visit each node
once.

### Where it is used

To recognize objects in a picture: the pixels are nodes, and neighbors with the same color are
connected.
