The edges of a graph of web pages say where the links on a page lead. But which pages link *to* a
page? If you need the answer often, build a second graph in which every edge is turned around:

```text
0 ---> 1 ---> 3            0 <--- 1 <--- 3
|      |      ^            ^      ^      |
v      v      |     ->     |      |      |
2 ---> 4 -----+            2 <--- 4 <----+
```

In the new graph, the neighbors of 3 are 1 and 4: the nodes whose edges led to 3 before.

### Your task

Write `reversed`. It returns a new graph with the same number of nodes, and does not change the old
one.

### Cost

O(n + e) for n nodes and e edges.

### Where it is used

Suppose you want to know from where a certain place can be reached. Turn the edges around, and
search from this place.
