On Linux, each file has an **inode**: a small record with its size, its owner, and the numbers of its blocks. It has room for only a few numbers. But files can be
long. What now?

The last entry of the inode leads to another block, which is full of numbers:

```text
inode        direct     17  18  25         the blocks 0, 1, 2 of the file
             indirect   90
                         |
block 90                31  32  40  41     the blocks 3, 4, 5, 6 of the file
```

Most files are small and need only the inode. For long ones, one more block has to be read. For very long files, there are tables of tables.

### Your task

Write `find_block`. It returns the number of the block with the content of the block `index` of the file. `indirect` is the content of the block with more numbers. If the file is
not that long, return `None`.
