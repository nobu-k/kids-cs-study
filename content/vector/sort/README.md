After `partition`, the pivot is in its final position. All that is left is to sort the elements
to its left and those to its right, and these two parts have nothing to do with each other.
**Quicksort** sorts each of them in the same way: partition it, then sort both sides, and so on.

```text
[ 7 | 2 | 9 | 1 | 5 ]     partition: the pivot 5 goes to position 2
[ 2 | 1 ] 5 [ 7 | 9 ]     sort both sides
  1 | 2   5   7 | 9       done
```

### Your task

`sort` is provided. It calls `sort_range` (`_sort_range` in Python) for the whole vector, and
this is the method to write. It sorts the positions from `low` up to, but not including,
`high`, and calls **itself** for the two sides. This is called *recursion*, and the topic
[Recursion](#section=recursion/digit_sum) explains it slowly. You can also do that one first.

Every recursion needs a case in which it stops. Which parts are so short that there is nothing
to sort? Remember that the pivot itself belongs to neither side.

### Cost

If the pivot splits a part roughly in the middle, about log n rounds of splitting are enough,
and each round takes O(n): O(n log n) in total.

But if the pivot is always the smallest or the largest element, one side is empty and the other
hardly shorter than before: O(n²). With the last element as the pivot, this happens for a
vector that is *already sorted*.

### In standard libraries

Rust `sort_unstable` and C++ `std::sort` are based on quicksort. They choose the pivot more
carefully and switch to another method if the splits are too uneven. Rust `sort` and Python
`sort` merge sorted pieces instead.
