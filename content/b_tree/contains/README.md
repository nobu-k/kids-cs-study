A database lies on a disk, and the disk always reads a whole block at once, with thousands of bytes. So it is a waste to read a block for
a single key, as in a binary tree. In a **B-tree**, each node fills a block and has **many** keys:

```text
                 [20   50]
              /      |      \
       [5 10]   [30 35 40]   [60 70]

smaller than 20    between      greater than 50
```

A real node has hundreds of keys, so the tree has only three or four levels.

### Your task

Write `contains`. It returns whether the key is in the tree.
