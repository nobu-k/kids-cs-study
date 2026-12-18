Many connections work in both directions: if Ada is a friend of Ben, then Ben is a friend of Ada. A
graph of such connections is called **undirected**. It is drawn without arrows:

```text
0 ----- 1        node   neighbors
|     /          0      1, 2
|   /            1      0, 2
| /              2      0, 1, 3
2 ----- 3        3      2
```

You do not need another class for it. An edge without a direction is the same as two edges, one in
each direction.

### Your task

Write `connect`. The two nodes are always different.

### Cost

O(1). Each connection is stored twice.
