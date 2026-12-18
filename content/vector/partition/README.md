This section prepares the next sorting method, quicksort. Pick one element, the **pivot**, and
rearrange the others so that the smaller ones are to its left and the rest to its right:

```text
before     [ 7 | 2 | 9 | 1 | 5 ]     the pivot is the last element, 5
partition  [ 2 | 1 | 5 | 7 | 9 ]     smaller than 5, then 5, then the rest
```

The elements are not sorted yet. But the pivot is already in its final position, because
everything that belongs before it is before it.

### Your task

Write `partition` (`_partition` in Python). It works on a part of the vector: the positions
from `low` up to, but not including, `high`. There is at least one. The pivot is the last
element of this part, at `high - 1`. Return the position where it ends up.

Collect the smaller elements at the front, as `retain` does with the elements to keep: go
through the part, swap each element that is smaller than the pivot to the next position at the
front, and count on. At the end, swap the pivot to the position after the smaller elements.

### Cost

O(n): one pass over the part.

### In standard libraries

Rust `select_nth_unstable` and C++ `std::nth_element`, `std::partition` are based on this idea.
