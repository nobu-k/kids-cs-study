`rotate_left(count)` takes `count` elements away at the front, one after the other, and adds them at
the back:

```text
before          7   2   9   5   1
rotate_left(2)  9   5   1   7   2
```

This is useful when a group takes turns: whoever was at the front joins the back of the line again.

### Your task

Write `rotate_left`. You do not need to think about slots here: the deque already has methods for
both ends.

`count` may be larger than the number of elements. Then some elements go around more than once. But
what if the deque is empty?

### Cost

O(count). No matter how many elements the deque has, the others do not move.

### In standard libraries

Rust `VecDeque::rotate_left` · C++ `std::rotate` · Python `collections.deque.rotate(-count)`
