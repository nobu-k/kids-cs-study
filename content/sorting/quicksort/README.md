After `partition`, the numbers that are equal to the pivot are in their final place. The smaller
ones are on the correct side, and so are the larger ones. They only have to be sorted among
themselves, and the two sides have nothing to do with each other.

```text
[ 5 | 2 | 9 | 5 | 1 | 7 | 5 ]
[ 2 | 1 | 5 | 5 | 5 | 7 | 9 ]        partition around 5
[ 2 | 1 ]           [ 7 | 9 ]        sort these two parts in the same way
```

### Your task

`quicksort` is provided. It calls `sort_range` for the whole list, and this is the function to
write. It sorts the positions from `low` up to, but not including, `high`.

Merge sort does the main work *after* its recursive calls, when it merges. Here it is the other way
round: `partition` comes first, and after the two calls nothing is left to do.

### Cost

If the pivot is somewhere in the middle of the sorted numbers, both sides are much shorter than the
list, and the cost is O(n log n), as for merge sort. But if each pivot happens to be the smallest or
largest number, only one number gets its place each time: O(n²).

To avoid that, `partition` uses the number in the middle of the list. This makes sorted lists fast.
Choosing a random position is even safer, because then no list is bad every time.
