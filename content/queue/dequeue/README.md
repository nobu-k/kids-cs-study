`dequeue` removes the element that has been in the queue for the longest time, and returns it. No
other element moves. Only the front does, to the next slot:

```text
slot         0   1   2   3
before     [ 5 |   | 2 | 9 ]     front 2, length 3
dequeue()  [ 5 |   |   | 9 ]     front 3, length 2, returns 2
dequeue()  [ 5 |   |   |   ]     front 0, length 1, returns 9
```

### Your task

Write `dequeue`. After the last slot, the front continues at slot 0, as in `enqueue`.

Leave the slot empty. The comment in the code says what to do if the queue is empty.

### Cost

O(1): the number of elements does not matter. Removing the first element of a vector takes O(n).

### In standard libraries

Rust `VecDeque::pop_front` · C++ `std::queue::pop` (returns nothing) · Python
`collections.deque.popleft`
