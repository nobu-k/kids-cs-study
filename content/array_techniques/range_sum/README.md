The hiking app wants to answer questions: how many meters did you go up from day 2 to day 4? From day 10 to
day 200? There may be thousands of such questions, and adding up the days for each of them is slow.

But the prefix sums know the answer already:

```text
position          0     1     2     3     4
numbers:          3     1     4     1     5
                        └─── 1 + 4 + 1 ───┘         range_sum(prefix, 1, 4) = 6

prefix:     0     3     4     8     9     14
position    0     1     2     3     4     5

the first 4 numbers:   9
the first 1 number:    3        9 - 3 = 6
```

### Your task

Write `range_sum`. It gets the prefix sums, and not the numbers. It returns the sum of the numbers from
position `low` up to, but not including, `high`.

### Cost

**O(1)**, no matter how long the range is. The preparation takes O(n), but only once. That is worth it as
soon as there are several questions. Press **Measure** to compare it with adding up.

There is one condition: the numbers must not change. After a change, all later sums would be wrong.

### You will meet this again

Databases and statistics use this trick for sums of periods, and cameras use it in two dimensions: the
brightness of any rectangle in a picture needs only four numbers. The condition is always the same, that
you can **take away** what is too much.
