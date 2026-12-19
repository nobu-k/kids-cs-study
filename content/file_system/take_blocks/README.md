Which blocks are free? The file system keeps a **bitmap**: one bit for each block. For a disk with a billion blocks, this takes 125 MB, very little for such a disk.

```text
block   0  1  2  3  4  5  6  7
used    x  x  .  x  .  .  x  .

3 blocks:  2, 4, 5
```

The blocks of a file need not be next to each other. If they are, it is faster, because a disk likes to read in order. Otherwise, the file is *fragmented*.

### Your task

Write `take_blocks`. It returns the numbers of the first `count` free blocks, or `None` if there are not enough.

### Deleting is easy

To delete a file, only its bits are cleared. The content stays on the disk until somebody needs the blocks. That is why deleted photos can often be rescued, also by
people who should not see them.
