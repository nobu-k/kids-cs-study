`replace(value)` removes the smallest element and adds a new one. You could call `pop` and then
`push`, but one step is enough: the new element takes the place of the old one, and sinks.

```text
before       [ 1 | 3 | 2 | 8 | 4 ]
replace(6)   [ 6 | 3 | 2 | 8 | 4 ]
             [ 2 | 3 | 6 | 8 | 4 ]         returns 1
```

### Your task

Write `replace`. It returns the old smallest element. The heap has at least one element.

In Rust, `std::mem::replace(&mut self.items[0], value)` stores a new value and returns the old one.

### What it is good for

Suppose you want the 10 largest of a million numbers. You do not have to sort them all. Keep the
best 10 so far in a min-heap. Its smallest element is the one that is the first to go: if the next
number is larger, it replaces that element. The last test does this.

### Cost

O(log n). Finding the k largest of n elements this way takes O(n log k), and only k of them are in
memory.

### In standard libraries

Python `heapq.heapreplace` · Rust: assign to `BinaryHeap::peek_mut`
