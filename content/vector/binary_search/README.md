`index_of` may have to look at every element. If the vector is **sorted**, there is a much faster
way. Look at the element in the middle: if it is too small, everything to its left is too small as
well, so you can ignore that half. If it is too large, ignore the right half. Then do the same with
the rest.

```text
Search for 9. The part still to search is from low up to, but not including, high.

index    0   1   2   3   4   5   6
       [ 1 | 2 | 4 | 5 | 7 | 9 | 12 ]

low = 0, high = 7:  middle = 3,  5 is too small
low = 4, high = 7:  middle = 5,  9 is found, return 5
```

### Your task

Write `binary_search`. It returns the position of an element equal to the given value, or `None` if
there is none. If several are equal, any of their positions will do.

The value is missing if nothing is left to search, i.e. if `low` reaches `high`. Take care to
exclude the middle itself in every step. Otherwise the part may stop shrinking, and the loop never
ends. (If that happens, press **Stop**.)

### Cost

O(log n): twice as many elements take just one more step. A million elements take about 20. A test
counts your comparisons.

Press **Measure** to compare it with `index_of`.

### In standard libraries

Rust `binary_search` · C++ `std::lower_bound` · Python `bisect.bisect_left`
