An SSD has no arm, but its memory wears out: each block survives only some thousand erasures. If the same file is saved every second, its block would be dead after an hour.

So the SSD cheats. "Block 5" is never at the same place: for each write, it takes **another** block, the one that has been erased least often, and remembers in a table where it is now:

```text
block     0     1     2     3
erased    900   12    870   35
used      x     x

write: to the block 3 (35), not to 1 (12), because that one is used
```

So all blocks get old at the same speed. This is called *wear leveling*.

### Your task

Write `choose_block`. It returns the free block that has been erased least often, or `None` if none is free. If several are equal, take the first one.
