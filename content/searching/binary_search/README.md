If a list is **sorted**, you need not look at every number. Look at the one in the middle: if it is too
small, everything to its left is too small as well, so you can ignore that half. If it is too large,
ignore the right half. Then do the same with the rest.

```text
Search for 9. The part still to search is from low up to, but not including, high.

position   0   1   2   3   4   5   6
         [ 1 | 2 | 4 | 5 | 7 | 9 | 12 ]

low = 0, high = 7:  middle = 3,  5 is too small
low = 4, high = 7:  middle = 5,  9 is found, return 5
```

### Your task

Write `binary_search`, with a loop. It returns the position of the wanted number, or `None` if it is not
there. If it occurs several times, any of its positions will do.

The number is missing if nothing is left to search, i.e. if `low` reaches `high`. Take care to
exclude the middle itself in every step. Otherwise the part may stop shrinking, and the loop never
ends. (If that happens, press **Stop**.)

### Cost

O(log n): twice as many numbers take just one more step. A million numbers take about 20.

Press **Measure** to compare it with `linear_search`.

### In standard libraries

Rust `binary_search` · C++ `std::binary_search` · Python has only the variant of the last section of this
topic: `bisect.bisect_left`
