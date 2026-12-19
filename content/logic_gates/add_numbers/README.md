Now put the adders side by side. Each one adds a column, and gives its carry to the next one:

```text
         a3 b3    a2 b2    a1 b1    a0 b0
          |  |     |  |     |  |     |  |
carry <- [add] <- [add] <- [add] <- [add] <- 0
           |        |        |        |
        digit 3  digit 2  digit 1  digit 0
```

This is how the adder in a real processor works, only with 64 columns.

### Your task

Write `add_numbers`. Both lists have the same length, and so has the result. If there is a carry at the end, it
does not fit anymore and gets lost.
