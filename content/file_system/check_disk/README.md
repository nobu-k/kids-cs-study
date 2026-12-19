To write a file, several blocks are changed: the bitmap, the inode, the folder, the content. What if the power fails in between? Then they do not fit together
anymore. After the restart, a program compares them:

```text
bitmap           x  x  x  .  x
file A           0  1
file B              1  4

block 1   used by two files          dangerous: both write to it
block 2   marked, but no file has it       lost room
```

### Your task

Write `check_disk`. It returns two lists: the **lost** blocks, which are marked as used although no file has them, and the **shared** ones, which belong to more than one
file.

### Nobody likes to wait

For a large disk, this takes hours. Modern file systems write a **journal** first, like the log of a database. Then, after a crash, they only have to look at
the last lines.
