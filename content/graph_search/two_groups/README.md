`fill_groups` finds the groups of all nodes that it can reach. But a graph can have several components. In a
class, there may be children who have nothing to do with the others:

```text
0 ----- 1        3 ----- 4        6
        |        |
        2        5

groups:  0, 1, 0      0, 1, 1      0
```

So one search is not enough. You know the solution from `components`: go through all nodes, and begin a new
search at each one that has no group yet. In each component, you can choose the group of the first node. If
one of the components is impossible, the whole graph is.

### Your task

Write `two_groups`. It returns a list with the group of each node, 0 or 1, or `None` if it is impossible.

In Rust, `fill_groups` works with a list of `Option<usize>`. At the end, `groups.into_iter().collect()` turns it
into an `Option<Vec<usize>>`.

### Cost

O(n + e) for n nodes and e edges. All searches together visit each node once.
