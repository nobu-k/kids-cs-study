To read a binary number, add up the values of all digits that are 1. In our lists, the last digit comes first, so the
values grow from the left to the right:

```text
bits      1   0   1   1
values    1   2   4   8        1 + 4 + 8 = 13
```

### Your task

Write `to_number`, the opposite of `to_bits`.
