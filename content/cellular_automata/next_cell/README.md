Imagine a row of cells. Each one is empty (0) or full (1). In the next row, a cell depends only on the three cells above it:
left, middle and right. There are eight cases, so a rule consists of eight bits:

```text
above      111  110  101  100  011  010  001  000
below       0    0    0    1    1    1    1    0         00011110 in binary is 30
```

So this rule is called **rule 30**. The case `110` is the binary number 6, and its result is the bit number 6 of the rule,
counted from the right, beginning with 0.

### Your task

Write `next_cell`. It returns the new cell, 0 or 1. In the next section, you will see what grows out of this.
