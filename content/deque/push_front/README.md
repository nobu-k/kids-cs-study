A **deque** (say "deck") is a *double-ended queue*. You can add and remove elements at both ends, so
it can be used as a queue, as a stack, and as anything in between.

It is built like the array-based queue: the elements lie in a ring, where slot 0 comes after the
last slot. The methods you know from the queue are provided here: `push_back` (there called
`enqueue`), `pop_front` (`dequeue`) and `grow`. What is new is that the front can also move
*backwards*:

```text
slot             0   1   2   3
               [   | 7 | 2 |   ]     front 1, length 2
push_front(9)  [ 9 | 7 | 2 |   ]     front 0, length 3
push_front(5)  [ 9 | 7 | 2 | 5 ]     front 3, length 4
```

From the first to the last element, this deque now contains 5, 9, 7, 2.

### Your task

Write `push_front`. The new element goes into the slot *before* the front, and that slot becomes the
front. Before slot 0 comes the last slot.

Watch out in Rust: `front` is a `usize`, which cannot be negative, so `self.front - 1` panics if
`front` is 0. If you add the capacity first, the result never gets below zero, and `%` does the
rest.

If all slots are in use, call `grow` first (`_grow` in Python).

### Cost

O(1) on average. In a vector, adding an element at the front moves all the others: O(n).

Press **Measure** to see the difference.

### In standard libraries

Rust `VecDeque::push_front` · C++ `std::deque::push_front` · Python `collections.deque.appendleft`
