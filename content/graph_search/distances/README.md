Breadth-first search visits the near nodes before the far ones. So when it finds a node for the
first time, it has used one of the **shortest ways** to it. All you have to do is to count the
steps:

```text
0 ---> 1 ---> 3        node        0  1  2  3  4  5
|      |      ^        distance    0  1  1  2  2  None
v      v      |
2 ---> 4 -----+        5
```

The distance of a new node is the distance of the node from which it was found, plus one. The 3 can
also be reached through 4 in three steps. But then it has been found already.

### Your task

Write `distances`. It returns a list with the distance of each node from `start`. The distance is
`None` for nodes that cannot be reached, like the 5 above.

You do not need a second list for the nodes that have been found: a node has been found if its
distance is not `None`.

### Cost

O(n + e) for n nodes and e edges.

### Where it is used

How many friends of friends are between two people? How many moves does a puzzle need? Each state of
a puzzle is a node, and each move is an edge.

This works only if all steps count the same. If roads have different lengths, a way with more steps
can be shorter. The next topic is about that.
