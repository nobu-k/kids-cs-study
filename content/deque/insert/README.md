To insert an element in the middle of a vector, you have to move all elements behind it. A deque has
a choice. It can also move the elements *in front of* the new one, because there may be room before
the front, too. So it moves whichever side has fewer elements:

```text
position          0   1   2   3   4   5
before            7   2   9   5   1
insert(1, 4)      7   4   2   9   5   1       moves only the 7, to the front
insert(4, 4)      7   2   9   5   4   1       moves only the 1, to the back
```

### Your task

Write `insert`. The check of the position is provided. There is a simple way that needs no new
calculation with the ring:

1. Add the new element at the end that is closer to `position`, with `push_front` or `push_back`.
2. Swap it with its neighbour, again and again, until it is at `position`.

`slot` (`_slot` in Python) tells you where an element is. To swap two slots in Rust, use
`self.buffer.swap(a, b)`.

### Cost

O(n), since in the middle half of the elements have to move. But near either end it is fast. In a
vector that is true only near the back.

### In standard libraries

Rust `VecDeque::insert` · C++ `std::deque::insert` · Python `collections.deque.insert`
