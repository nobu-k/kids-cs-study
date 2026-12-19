In the topic Database, you joined two tables with a hash map. It must fit into the memory. If both tables are **sorted** by the key, there is
a way without any map: go through both at the same time.

```text
customers   1     2     4                each customer is there once
orders      1  1  3     4  4  5
            |  |        |  |
pairs      (0,0) (0,1) (2,3) (2,4)       positions in both tables
```

The smaller key cannot have a partner anymore, so move on there. Each row is visited once.

### Your task

Write `merge_join`. Both lists contain keys in sorted order. Return pairs of positions: the customer, and the order.

### When is a table sorted?

Often, it is sorted already, because an index like a B-tree returns its rows in order. Then this join is the fastest one.
