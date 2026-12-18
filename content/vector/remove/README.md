`remove` is the opposite of `insert`. It takes out the element at a position and returns it.
The elements after it move one slot to the left to close the gap:

```text
index        0   1   2   3
before     [ 7 | 5 | 2 | 9 ]     length 4
remove(1)  [ 7 | 2 | 9 |   ]     length 3, returns 5
```

### Your task

Write `remove`. The check of the index is provided. As with `pop`, the slot that is no
longer in use must be empty afterwards.

This time the elements move to the left. In which order do you have to move them now?

### Cost

Like `insert`: O(n) at the front, and fast near the end.

### In standard libraries

Rust `Vec::remove` · C++ `erase` · Python `pop(index)` or `del v[index]`
