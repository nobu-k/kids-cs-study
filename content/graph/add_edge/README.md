A **graph** describes things and the connections between them: cities and roads, people and their
friends, web pages and links. The things are called **nodes**, and the connections **edges**.

A tree is a graph, too, but in a tree every node has only one parent. In a graph, any node can be
connected with any other one, and there can be several ways between two nodes, or none.

Here the nodes are numbers, and every edge has a direction, like a one-way street:

```text
0 ---> 1 ---> 3        node   neighbors
|      |      ^        0      1, 2
v      v      |        1      3, 4
2 ---> 4 -----+        2      4
                       3
                       4      3
```

The usual way to store a graph is on the right: for each node, a list of its **neighbors**, the
nodes to which an edge leads from it. These are called *adjacency lists*.

### Your task

Write `add_edge`. It adds an edge that leads from `source` to `target`, but not back. The new
neighbor goes to the end of the list.

Each edge is added only once, so you do not need to check whether it is there already.

### Cost

O(1). With n nodes and e edges, the graph needs O(n + e) memory.

### In standard libraries

Neither Rust, C++ nor Python has a graph. Popular packages are `petgraph` for Rust, Boost for C++
and `networkx` for Python.
