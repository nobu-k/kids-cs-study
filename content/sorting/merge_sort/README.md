`merge` is fast, but it needs sorted lists. Where do they come from? The answer sounds like
cheating: from merge sort itself.

1. Split the list into two halves.
2. Sort each half with `merge_sort`.
3. Merge the sorted halves.

This works because the halves get shorter and shorter. In the end they have a single number, and a
list with a single number is always sorted. To solve a problem by dividing it into smaller ones of
the same kind is called **divide and conquer**.

```text
7, 2, 9, 5
7, 2            9, 5          split
7      2        9      5      split
2, 7            5, 9          merge
2, 5, 7, 9                    merge
```

### Your task

Write `merge_sort`. It returns a new list. Every recursion needs a case in which it does not call
itself: which lists are sorted without doing anything?

### Cost

A list with 1,000 numbers can be halved about 10 times until only single numbers are left. On each
of these 10 levels, merging touches every number once: about 10,000 steps instead of the 250,000 of
insertion sort for mixed numbers. For n numbers, it is O(n log n). Press **Measure** to compare
them.
