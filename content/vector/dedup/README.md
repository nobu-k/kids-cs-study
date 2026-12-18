`dedup` shortens every run of equal elements to a single one:

```text
before   [ 7 | 7 | 2 | 2 | 2 | 7 ]     length 6
dedup()  [ 7 | 2 | 7 |   |   |   ]     length 3
```

Only **neighbours** are compared, so the 7 at the end stays. If the vector is sorted, equal
elements are always next to each other, and `dedup` leaves each value exactly once.

### Your task

Write `dedup` in a single pass. The idea is the same as in `retain`: collect the elements to
keep at the front, count them, and cut off the rest. What differs is the decision. An element
is kept if it is the first one, or if it differs from the last element that was kept.

### Cost

O(n), and no second buffer.

### In standard libraries

Rust `Vec::dedup` · C++ `std::unique` followed by `erase` · Python: none; `itertools.groupby`
finds the runs
