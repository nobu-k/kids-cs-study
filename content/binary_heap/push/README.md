A new element has to go to the end of the array, because the tree must not have gaps. But there it
may be smaller than its parent. Then both are swapped, and the new element rises by one level. This
repeats until it is in the right place:

```text
push(1)             1 < 5, swap         1 < 2, swap

      2                   2                   1
    /   \               /   \               /   \
   3     5             3     1             3     2
  / \   /             / \   /             / \   /
 7   4 1             7   4 5             7   4 5

[2 3 5 7 4 1]       [2 3 1 7 4 5]       [1 3 2 7 4 5]
```

No other elements have to be checked. If the new element is smaller than its parent, it is also
smaller than everything else below that parent.

### Your task

`push` is provided. It appends the element and calls `sift_up` (`_sift_up` in Python), and this is
the method to write. It lets the element at a position rise until its parent is not greater, or
until it is at the top.

### Cost

O(log n): a tree with a million elements has only 20 levels, and the element rises one level at a
time.

### In standard libraries

Rust `BinaryHeap::push` · C++ `std::priority_queue::push` · Python `heapq.heappush`
