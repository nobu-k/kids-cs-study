If the elements are sorted already, you do not need any rotations. You can choose the right root at
once: the element in the **middle**. Then both sides get the same number of elements, or nearly so.

```text
1, 2, 3, 4, 5, 6, 7

1, 2, 3    4    5, 6, 7               4
                                    /   \
1  2  3         5  6  7            2     6
                                  / \   / \
                                 1   3 5   7
```

What remains on the left is sorted as well, and the left side of the tree is built from it in the
same way. This is binary search, written down as a tree.

### Your task

`from_sorted` is provided. It calls `build` (`_build` in Python), and this is the method to write.
It creates a tree from a part of the elements and returns its root.

- In Python, the part is given by two positions: from `low` up to, but not including, `high`.
- In Rust, it is given as a slice. `&values[..i]` and `&values[i + 1..]` are the parts before and
  after the position `i`. `values[i].clone()` copies an element.

The middle is at half of the length, rounded down. Do not forget the heights.

### Cost

O(n). Inserting the elements one by one takes O(n log n).

### In standard libraries

Rust uses this trick in `BTreeSet::from`: it sorts the elements and then builds the tree at once.
C++ `std::set` has a constructor that is O(n) for sorted input.
