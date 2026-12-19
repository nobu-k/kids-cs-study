A disk knows no files, only numbered **blocks** of a fixed size, e.g. 4096 bytes. It can only read and write whole blocks. Files, folders and names are an invention of the
**file system**, the part of the operating system that you build in this topic.

A program wants 10 bytes, beginning at the byte 6 of a file. With blocks of 8 bytes, these are parts of two blocks:

```text
block        0               1               2
bytes        0 ........ 7    8 ....... 15    16 ...
wanted             6 7       8 ....... 15

pieces    (0, 6, 2)          (1, 0, 8)            block, start, length
```

### Your task

Write `pieces`. It returns the parts of the blocks that must be read: the number of the block, where the part starts in this block, and its length.
