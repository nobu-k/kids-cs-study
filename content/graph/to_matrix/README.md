Lists of neighbors are not the only way to store a graph. An **adjacency matrix** is a table with a
row and a column for each node. The entry in row a and column b says whether an edge leads from a to
b:

```text
                              to
                              0  1  2  3  4
0 ---> 1 ---> 3        from 0    x  x
|      |      ^             1          x  x
v      v      |             2             x
2 ---> 4 -----+             3
                            4          x
```

### Your task

Write `to_matrix`. It returns the table as a list of rows. Each entry is `True` or `False` (Rust:
`true` or `false`).

Be careful in Python: `[[False] * n] * n` contains the *same* row n times. If you change one row,
all of them change. Create each row separately, e.g. with `[[False] * n for _ in range(n)]`.

### Which one is better?

| | Lists | Matrix |
|---|---|---|
| Memory | O(n + e) | O(n²) |
| Is there an edge from a to b? | O(d) | O(1) |
| List the neighbors of a node | O(d) | O(n) |

Here, n is the number of nodes, e the number of edges, and d the number of neighbors of the node. In
a social network with a million people, each of them has perhaps a few hundred friends, but a row of
the matrix would have a million entries. Most graphs are like that, so lists are the usual choice. A
matrix is good for small graphs, or if most nodes are connected with each other.
