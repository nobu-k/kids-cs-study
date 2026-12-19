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

Write `fill_groups` (`_fill_groups` in Python). It begins at the node `start`, and writes the group of every
node that it can reach into the list `groups`. Nodes without a group have `None` there.

It returns `True` if it has worked. If two neighbors are in the same group, it returns `False` at once.

Every edge of the graph leads in both directions. The beginning is provided: the start is in group 0, and it
waits in the queue.

### Cost

O(n + e) for n nodes and e edges, like every breadth-first search.
