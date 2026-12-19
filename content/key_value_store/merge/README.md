The more tables there are, the slower `get` becomes. So in the background, the store merges two tables into one. Both are sorted, which makes it easy:

```text
newer   bee 7              dog None
older   ant 6     bee 6    cow 4      dog 4

merged  ant 6     bee 7    cow 4      dog None
                  |                   |
                  the newer value wins, also if it is a tombstone
```

The old value of `bee` is gone now, and its room is free again. This is called **compaction**.

### Your task

Write `merge`. It returns one sorted table. If a key is in both, only the pair of the newer table stays.

### When can a tombstone go?

Only when the **oldest** table takes part in the merge. Before that, an even older table could still have the key, and it would come back from the dead.
