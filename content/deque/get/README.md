A deque can do something that a chain of elements cannot: jump straight to any element. `get(0)` is
the first element, `get(1)` the second one, and so on, no matter where the front is.

```text
slot         0   1   2   3
           [ 9 |   | 7 | 2 ]     front 2, length 3
position     2       0   1
```

### Your task

`get` is provided. It checks the position and calls `slot` (`_slot` in Python), and this is the
method to write: it returns the slot of the element at a position.

You have used this calculation several times already. Now it gets a name, and later sections can use
it.

### Cost

O(1), as in a vector. It is only a little slower, because of the remainder.

### In standard libraries

Rust `VecDeque::get` · C++ `std::deque::operator[]` · Python `d[i]`, which is slow in the middle:
`collections.deque` is a linked list of small arrays.
