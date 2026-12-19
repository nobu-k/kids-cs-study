The runs are too large for the memory, but that does not matter: for merging, only the **front** of each run is needed.

```text
2 5 8     2 5 8     . 5 8     . 5 8     . 5 8
1 4 9     . 4 9     . 4 9     . 4 9     . . 9
3 7       3 7       3 7       . 7       . 7

          1         1 2       1 2 3     1 2 3 4
```

So 100 GB are sorted after reading them only twice: once for the runs, once for the merge.

### Your task

Write `merge_runs`. In each step, it appends the smallest number at the front of any run.

### A faster way

With a thousand runs, it is slow to look at all fronts in each step. A **binary heap** finds the smallest one in O(log k).
