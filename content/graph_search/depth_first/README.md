Which nodes can you reach from a given node? There are two famous ways to find out. The first one is
**depth-first search**: always go on to the next node that you have not seen yet. If there is none,
go back to where you came from, and try the next edge there.

```text
0 ---> 1 ---> 3        depth_first(0)     0, 1, 3, 4, 2
|      |      ^
v      v      |        0 -> 1 -> 3        nothing new at 3, back to 1
2 ---> 4 -----+        1 -> 4             3 is known already, back to 1, back to 0
                       0 -> 2             4 is known already, back to 0: finished
```

It works like walking through a tree with recursion. But there is an important difference: in a
graph, several ways can lead to the same node, and a way can even lead back to its beginning. So you
have to remember which nodes you have **visited**. Otherwise you would visit some nodes again and
again, and walk in circles forever.

### Your task

`depth_first` is provided. It creates a list in which no node is visited yet, and calls `visit`
(`_visit` in Python) for the first node. This is the method to write:

1. Mark the node as visited, and add it to `order`.
2. Visit each neighbor that has not been visited yet, in the order of the list.

### Cost

O(n + e) for n nodes and e edges: each node is visited once at most, and then each of its edges is
looked at once.
