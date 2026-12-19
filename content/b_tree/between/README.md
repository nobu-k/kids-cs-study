A hash map finds a single key as fast as a tree. So why do databases use trees? Because of questions like this:

```sql
SELECT * FROM trip WHERE day BETWEEN 30 AND 60;
```

In a B-tree, the keys are sorted, so the answers are neighbors. Only the children that touch the range are read:

```text
                 [20   50]
              /      |      \
       [5 10]   [30 35 40]   [60 70]
        skip       read       read
```

### Your task

Write the rest of `between`. It returns all keys from `low` to `high`, both included, in order.

A leaf is already done. In the other nodes, the keys at the positions from `first` up to, but not including, `last` are in the range. The children stand between the keys.

### In real databases

Often, only the leaves contain the rows, and each leaf knows the next one. This is a **B+ tree**: find the first leaf, and then just walk to the right. This is also why `ORDER BY` costs nothing
if there is an index on the column.
