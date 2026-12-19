Now use the index. Find the **last** entry that is not greater than the key that you want. The row can only be in the block that begins there.

```text
dog?    index   (ant, 0)   (cow, 3)   (fox, 6)
                            ^ last one that is not greater than dog

        read the rows 3, 4, 5:   cow   dog   eel
```

This works for a table with a billion rows as well: one look into the memory, one block from the disk.

### Your task

Write `find_in_table`. `table` is a sorted list of keys and values, and `index` has every `step`-th key with its position. Return the value, or `None`.
A key before the first entry is not in the table.
