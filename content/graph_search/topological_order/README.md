You get dressed: the socks have to be on before the shoes, the trousers before the shoes and the
belt. An edge means "has to happen before". A **topological order** is a list of all nodes in which
every edge leads forward:

```text
0 (socks) ------> 2 (shoes)
                  ^
1 (trousers) -----+            possible orders:  0, 1, 2, 3
     |                                           1, 3, 0, 2
     v                                           and others
3 (belt)
```

Which node can be the first one? One that has to wait for nothing: no edge leads to it. Take it, and
cross out its edges. Now other nodes may have nothing left to wait for. Continue like this:

```text
taken    number of edges that lead to 0, 1, 2, 3
         0  0  2  1        0 and 1 are ready
0        -  0  1  1
1        -  -  0  0        2 and 3 are ready
2        -  -  -  0
3
```

### Your task

Write `topological_order`. `in_degrees` (`_in_degrees` in Python) is provided. It counts the edges
that lead to each node. You do not have to remove edges from the graph: it is enough to reduce these
numbers.

Keep the nodes that are ready, but not taken yet, in a queue or a stack. It does not matter which of
them you take first. The tests accept every correct order.

If the graph has a cycle, there is no such order. How do you notice that? Return `None` then.

### Cost

O(n + e) for n nodes and e edges.

### Where it is used

Build tools use it to compile everything in the right order, and package managers to install what a
program needs first. This method is called *Kahn's algorithm*.
