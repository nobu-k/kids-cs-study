The smallest element is at the top. But if you take it away, there is a gap, and the tree must not
have gaps. The only element that can leave its place without a gap is the *last* one. So it moves to
the top, and from there it sinks to where it belongs:

```text
before     [ 1 | 3 | 2 | 8 | 4 | 5 | 7 ]
pop()      [ 7 | 3 | 2 | 8 | 4 | 5 ]         the last element moves to the top
           [ 2 | 3 | 5 | 8 | 4 | 7 ]         it sinks; returns 1
```

### Your task

Write `pop` with the help of `sift_down` (`_sift_down` in Python). The comment in the code says what
to do if the heap is empty. Also think about a heap with a single element: the last element *is* the
one at the top.

In Rust, `Vec::swap_remove` is made for exactly this. It is also a section of the topic about
vectors.

### Cost

O(log n). If you call `pop` until the heap is empty, the elements come out in ascending order.

### In standard libraries

Rust `BinaryHeap::pop` · C++ `std::priority_queue::pop` (returns nothing) · Python `heapq.heappop`
