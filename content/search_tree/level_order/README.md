`in_order` goes down to the bottom of the tree very soon. This is called *depth-first*. Sometimes
you want to see everything that is near the root first, level by level. This is called
**breadth-first**:

```text
            5                level 1
          /   \
        2       8            level 2
       / \     / \
      1   3   7   9          level 3

level_order()     5, 2, 8, 1, 3, 7, 9
```

Recursion does not help here, because neighbours in a level can be far away from each other in the
tree. But a *queue* does. It contains the nodes that have been discovered, but not visited yet:

```text
visited    queue afterwards
           5
5          2, 8
2          8, 1, 3
8          1, 3, 7, 9
1          3, 7, 9
```

Take a node from the front of the queue, and add its children at the back. Since the children join
the queue behind everyone else, the whole level is visited before them.

### Your task

Write `level_order`. You can use a queue of the standard library: in Python `deque` with `append`
and `popleft`, in Rust `VecDeque` with `push_back` and `pop_front`.

### Cost

O(n): each node joins the queue once and leaves it once.

### Where it is used

The same idea finds the shortest way through a maze or a network: everything that is one step away
is visited first, then everything that is two steps away, and so on.
