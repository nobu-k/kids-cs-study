Quicksort jumps between distant elements, which is slow in a linked list. **Merge sort** only walks
along lists, so it fits perfectly. With `split` and `merge`, most of the work is already done:

1. Split the list in half.
2. Sort each half, in the same way.
3. Merge the two sorted halves.

```text
7, 2, 9, 5, 1
7, 2, 9         5, 1        split
2, 7, 9         1, 5        sort both halves
1, 2, 5, 7, 9               merge
```

### Your task

Write `sort`. It calls itself for the two halves, so it needs a case in which it stops. Which lists
are sorted without doing anything?

### Cost

The list can be halved about log n times, and each round of merging takes O(n): O(n log n) in total.
Unlike quicksort, this is guaranteed, no matter in which order the elements are at first.

Merge sort is also *stable*: elements that are equal stay in the same order. That is why `merge` has
to prefer the first list.

### In standard libraries

C++ `std::list::sort` · Rust `slice::sort` and Python `sort` are stable as well, and they merge, too
