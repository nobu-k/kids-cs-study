A **queue** works like the line at a counter: new elements join at the back, and the element that
has waited longest leaves from the front.

Could you use a vector? Adding at the end is fast. But removing the first element moves all the
others, which is slow. A queue avoids that by leaving the elements where they are. Instead it
remembers where the first one is:

- **buffer**: a fixed number of slots, as in a vector;
- **front**: the slot of the first element;
- **length**: the number of elements.

When elements leave, free slots appear at the *start* of the buffer. To use them again, the queue
treats the buffer as a **ring**: after the last slot comes slot 0.

```text
slot           0   1   2   3
buffer       [   | 7 | 2 | 9 ]     front 1, length 3
enqueue(5)   [ 5 | 7 | 2 | 9 ]     front 1, length 4
```

From front to back, this queue contains 7, 2, 9, 5.

### Your task

Write `enqueue`. Which slot comes after the last element? Start from `front` and `length`, and
wrap around at the end of the buffer. The remainder operator `%` does this without an `if`.

If all slots are in use, call `grow` first (`_grow` in Python). It is provided for now.

### In standard libraries

Rust `VecDeque::push_back` · C++ `std::queue::push` · Python `collections.deque.append`
