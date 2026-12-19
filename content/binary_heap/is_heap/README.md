A **priority queue** always hands out the most urgent element, which is the *smallest* one here. A
**binary heap** does just enough work to know it.

A heap is a tree in which every element has up to two *children* below it. There is only one rule:
**no element is smaller than its parent.** So the smallest element must be at the top, the *root*.

```text
              1
          /       \
        3           2
      /   \       /   \
     7     4     9     5
    / \
   8   7
```

The two sides are independent: 3 is above 4 and 7, but next to 2.

Each level is filled from left to right. So the tree needs no links: the levels are written into an
array, one after the other:

```text
position     0   1   2   3   4   5   6   7   8
           [ 1 | 3 | 2 | 7 | 4 | 9 | 5 | 8 | 7 ]
```

You can calculate where the relatives of position `i` are:

- its children are at `2 * i + 1` and `2 * i + 2`;
- its parent is at `(i - 1) / 2`, rounded down.

### Your task

Write `is_heap` (`_is_heap` in Python), which checks the rule for all elements. It is easiest to
compare each element with its parent. Which element has none?

### Cost

O(n)

### In standard libraries

Python `heapq` is a min-heap, too. Rust `BinaryHeap` and C++ `std::priority_queue` have the
*largest* element at the top. C++ `std::is_heap` checks the order.
