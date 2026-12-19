The blocks of a file are all over the disk. Somebody has to remember their order. Memory cards use a simple method called **FAT**: a table says for each block which one
comes next.

```text
block       0    1    2    3    4    5
next       ---  ---   5   end   3    4

a file that begins at 2:    2 --> 5 --> 4 --> 3
```

It is a linked list, in which the links are stored in one table. The folder only has to know the first block.

### Your task

Write `follow_chain`. It returns all blocks of the file that begins with the block `first`, in order.

### The weak point

To read the end of a large file, all links before it have to be followed. The next section shows a better way.
