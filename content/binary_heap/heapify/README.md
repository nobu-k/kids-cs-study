If all elements are known in advance, you could `push` them one by one. That takes O(n log n) in the
worst case. There is a faster way: leave them in any order first, then repair the tree from the
bottom up.

The elements in the last level have no children, so each of them is already a tiny heap. Then go
backwards. At each position, both sides below it are heaps already, and only the element itself may
be too large. `sift_down` repairs exactly this.

```text
position       0   1   2   3   4   5
before       [ 9 | 7 | 5 | 2 | 8 | 1 ]
sift_down(2) [ 9 | 7 | 1 | 2 | 8 | 5 ]     5 sinks below 1
sift_down(1) [ 9 | 2 | 1 | 7 | 8 | 5 ]     7 sinks below 2
sift_down(0) [ 1 | 2 | 5 | 7 | 8 | 9 ]     9 sinks to the bottom
```

### Your task

`from_list` (Python) and `from_vec` (Rust) are provided. They take over the elements and call
`heapify` (`_heapify` in Python), which is the method to write.

You could begin at the last position. But it is enough to begin at the last one that has a child.
Which one is that?

### Cost

O(n), which is surprising for a loop that calls an O(log n) method. The reason: half of the elements
are in the last level and do not sink at all, a quarter can sink by only one level, and so on. Only
a few can sink far.

Press **Measure** to compare both ways. The elements are in descending order there, the worst case
for `push`.

### In standard libraries

Rust `BinaryHeap::from` · C++ `std::make_heap` · Python `heapq.heapify`
