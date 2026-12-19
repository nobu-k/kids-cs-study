Who wants all orders from March would have to read ten years. An index helps, but it needs room. There is something much smaller: the database
remembers only the **smallest and the largest** value of each block.

```text
orders between 300 and 350?

block 0     1 ... 120      skip
block 1   119 ... 310      read
block 2   305 ... 490      read
block 3   488 ... 700      skip
```

Two numbers for a thousand rows, and half of the work is gone. It works best when the rows are almost sorted, such as orders by their date.

### Your task

Write `blocks_to_read`. It returns the numbers of all blocks that **may** contain a value from `low` to `high` (both included).
