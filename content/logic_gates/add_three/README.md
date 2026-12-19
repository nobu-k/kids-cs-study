In a longer number, a column has **three** bits to add: one of each number, and the carry from the column on its
right.

```text
carry     1 1
            1 1          3
        +   0 1        + 1
          -----        ---
          1 0 0          4
```

The sum of three bits is at most 3, which is `11`. So a digit and a carry are still enough.

### Your task

Write `add_three`. It returns the digit and the carry. You can use `add_bits` twice. This circuit is called a
*full adder*.
