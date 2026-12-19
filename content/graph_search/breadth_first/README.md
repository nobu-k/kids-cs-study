The second famous way to search is **breadth-first search**. It does not follow one way to its end,
but spreads in all directions at the same speed, like a wave. First it visits the start, then all
nodes that are one step away, then those that are two steps away, and so on.

```text
0 ---> 1 ---> 3        breadth_first(0)     0, 1, 2, 3, 4
|      |      ^
v      v      |        0 steps   0
2 ---> 4 -----+        1 step    1, 2
                       2 steps   3, 4
```

A queue makes sure that the nodes are visited in this order. It contains the nodes that have been
found, but not visited yet:

```text
visited    queue afterwards
           0
0          1, 2
1          2, 3, 4
2          3, 4               4 has been found already
3          4
4
```

### Your task

Write `breadth_first`. The beginning is provided: the start has been found, and it waits in the queue. This is
a queue of the standard library: in Python `deque` with `append` and `popleft`, in Rust `VecDeque` with
`push_back` and `pop_front`.

`found` remembers which nodes have been **found**, not only which ones have been visited. Mark a node as soon
as it joins the queue. Otherwise it can join several times, like the 4 above.

### Cost

O(n + e) for n nodes and e edges, the same as depth-first search.

### Depth or breadth?

If you replace the queue by a *stack*, the search goes into the depth: the node that was found last
is visited first. With recursion you do not see this stack, but it is there: it contains the calls
that are not finished yet.
