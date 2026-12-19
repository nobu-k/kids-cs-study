Somebody searches for "white whale". Both words must be in the text. The index has a list for each of them, and the answer is what they have in
common:

```text
white   0   3   5   8   9
whale   0   2   5   7   9
        =           =   =
```

The lists can have millions of numbers. But both are **sorted**! So put one finger on each list. If the numbers are different, the smaller one cannot
appear in the other list anymore: move this finger on.

### Your task

Write `intersect`. It returns the numbers that are in both sorted lists, in O(n + m).

### Three words

Then intersect the result with the third list. Begin with the shortest lists: the result can only get shorter.
