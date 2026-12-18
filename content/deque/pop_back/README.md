`pop_back` removes the last element and returns it. Together with `push_back` it makes the deque a
stack.

```text
slot         0   1   2   3
before     [ 9 |   | 7 | 2 ]     front 2, length 3
pop_back() [   |   | 7 | 2 ]     front 2, length 2, returns 9
pop_back() [   |   | 7 |   ]     front 2, length 1, returns 2
```

### Your task

Write `pop_back`. There is no field for the slot of the last element, but you can calculate it from
`front` and `length`. It may lie before the front, as in the first line above.

Leave the slot empty. The comment in the code says what to do if the deque is empty.

### Cost

O(1). Nothing moves, not even the front.

### In standard libraries

Rust `VecDeque::pop_back` · C++ `std::deque::pop_back` (returns nothing) · Python
`collections.deque.pop`
