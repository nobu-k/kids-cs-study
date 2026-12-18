A teacher wants to divide a class into two groups, so that nobody is in the same group as someone
they quarrel with. The children are nodes, and a quarrel is an edge. Is it possible?

```text
0 ----- 1              0 ----- 1
|       |              |     /
|       |              |   /
|       |              | /
3 ----- 2              2

groups: 0, 1, 0, 1     impossible
```

A graph that can be divided like this is called **bipartite**. You do not have to try all
possibilities. Put the first node into group 0. Then all its neighbors *must* be in group 1, their
neighbors in group 0 again, and so on. There is never a choice. If two neighbors end up in the same
group, it is impossible.

### Your task

Write `two_groups`. It returns a list with the group of each node, 0 or 1, or `None` if it is
impossible. Use a search of your choice, for example with a queue.

Every edge of the graph leads in both directions. The graph can have several components, so one
search may not be enough. In each component, you can choose the group of the first node.

### Cost

O(n + e) for n nodes and e edges.
