A shop writes down its profit for each day. On some days, it loses money. Which period in a row was the
best one, and how much was earned in it?

```text
profit:   -2    1   -3    4   -1    2    1   -5    4

                        [ 4   -1    2    1 ]             4 - 1 + 2 + 1 = 6
```

The loss of 1 in the middle belongs to the best period: without it, the two halves could not be connected.

There are about n² / 2 periods. But ask a smaller question for each day: **what is the best period that
ends today?**

```text
profit:              -2    1   -3    4   -1    2    1   -5    4
best, ending today:  -2    1   -2    4    3    5    6    1    5
                           ↑         ↑
                       the sum before is negative: better begin again
```

### Your task

Write `largest_sum`. It returns the largest sum of a period with at least one day. There is at least one
number, and all of them may be negative.

### Cost

O(n) in a single pass, and it remembers only two numbers. This is called **Kadane's algorithm**. It is a
tiny piece of *dynamic programming*: the answer for today is built from the answer for yesterday.
