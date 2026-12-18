`reverse` turns the order of the elements around, without a second buffer:

```text
before     [ 7 | 5 | 2 | 9 | 1 ]
reverse()  [ 1 | 9 | 2 | 5 | 7 ]
```

The first element trades places with the last one, the second with the second to last, and so
on. An element that is exactly in the middle stays where it is.

### Your task

Write `reverse`. `self.swap(i, j)` from an earlier section exchanges two elements.

Before you write the loop, answer two questions:

- Which position does the element at index `i` trade places with?
- How many swaps are necessary? If you go through *all* positions, every pair is swapped
  twice, and nothing changes in the end.

### Cost

O(n): about n / 2 swaps.

### In standard libraries

Rust `reverse` · C++ `std::reverse` · Python `reverse`
