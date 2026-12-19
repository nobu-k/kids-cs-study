Does a number occur twice in a list? If you know nothing else, you can compare each number with all
the others:

```text
7  2  9  2

7 = 2 ?    7 = 9 ?    7 = 2 ?
           2 = 9 ?    2 = 2 !
```

How many steps are that? This time, a step is a comparison. If no number occurs twice, you need all of them:

```text
1,000 numbers        499,500 steps
2,000 numbers      1,999,000 steps      4 times as many
```

There are twice as many numbers, and each of them has twice as many others. So it takes **4 times** as long.
This cost is written as **O(n²)**.

### Your task

Write `has_duplicates`. It returns whether a number occurs more than once. Compare all pairs, with a
loop inside of a loop.

Then press **Measure** to compare it with `largest`, which is O(n).

### Why the difference matters

For n numbers, there are n * (n - 1) / 2 comparisons:

| n | comparisons |
|---|---|
| 10 | 45 |
| 1,000 | 499,500 |
| 1,000,000 | 499,999,500,000 |

For short lists, there is hardly a difference between O(n) and O(n²). But for a million numbers, `largest` takes a
moment, and this method minutes or even hours. The factor 1/2 does not change that, so it is left out.

O(n²) is also called *quadratic*. You will find better ways to do this in the topics Sorting and Hash map.
