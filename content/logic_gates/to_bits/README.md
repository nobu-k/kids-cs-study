In a decimal number, each digit counts ten times as much as the one on its right. In a binary number, it is two
times:

```text
  8   4   2   1
  1   1   0   1        8 + 4 + 1 = 13
```

A circuit adds from the right to the left, as you do on paper. So we store the bits in this order, **the last digit
first**:

```text
to_bits(13, 4)  ->  [1, 0, 1, 1]
```

### Your task

Write `to_bits`. It returns the last `count` bits of a number. Zeros at the end fill up the list.
