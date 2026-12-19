A new key always goes into a **leaf**. If the leaf is too full, it is divided, and its middle key moves up into the parent. Then the parent
may be too full, and so on. If this reaches the root, the tree gets a new root, and is one level higher.

```text
insert 50                                     [30]
[10 20 30 40]   ->  [10 20 30 40 50]  ->     /    \
                       too many          [10 20]  [40 50]
```

### Your task

Write the middle part of `insert_below`. It inserts the key into the tree below the node. If the **node itself** was divided, the last line
returns its middle key and the new node, otherwise `None`.

The function `insert` for the whole tree is provided. It creates a new root if necessary.
