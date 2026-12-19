Imagine computers that are connected by cables, one after the other. At any time, somebody asks: can
computer 3 reach computer 5? You could search through the graph each time. **Union-find** answers
such questions almost immediately. It keeps track of *groups*, and it can do two things: find out to
which group an element belongs, and unite two groups.

### Model

Each group has a leader. Each element knows one other element of its group, its **parent**. If you
go from parent to parent, you arrive at the leader, whose parent is the leader itself. So each group
is a tree, the leader is its **root**, and a list is enough to store all of them:

```text
element   0   1   2   3   4   5
parent    1   1   1   2   5   5             1         5
                                           / \        |
                                          0   2       4
                                              |
                                              3
```

### Your task

Write `find`. It returns the root of the tree to which `element` belongs. The list stays as it is.

Two elements are in the same group if `find` returns the same root for both. In the picture,
`find(3)` and `find(0)` are both 1, but `find(4)` is 5.
