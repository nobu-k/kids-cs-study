Does a number occur twice in a list? If you know nothing else, you can compare each number with all
the others:

```text
7  2  9  2

7 = 2 ?    7 = 9 ?    7 = 2 ?
           2 = 9 ?    2 = 2 !
```

### Your task

Write `has_duplicates`. It returns whether a number occurs more than once. Compare all pairs, with a
loop inside of a loop.

### Cost

For n numbers, the outer loop has n rounds, and each time the inner loop has up to n rounds. If there
are no duplicates, there are n * (n - 1) / 2 comparisons:

| n | comparisons |
|---|---|
| 10 | 45 |
| 100 | 4,950 |
| 1,000 | 499,500 |
| 1,000,000 | 499,999,500,000 |

With **twice** as many numbers, there are about **four times** as many steps. With ten times as many,
there are a hundred times as many. This is written as **O(n²)** and called *quadratic*. The factor 1/2
does not matter, just as before.

Press **Measure** to compare it with `largest`, which is O(n). For short lists, there is hardly a
difference. But for a million numbers, `largest` takes
a moment, and this method minutes or even hours.

You will find better ways to do this in the topics Sorting and Hash map.
