`push` adds an element at the end. `pop` takes it away again and returns it:

```text
before   [ 7 | 2 | 9 |   ]     length 3
pop()    [ 7 | 2 |   |   ]     length 2, returns 9
```

### Your task

Write `pop`. Two things to watch out for:

- The slot of the removed element must be empty afterwards. Otherwise the vector would keep
  an element alive that nobody can reach anymore.
- The vector may be empty. The comment in the code says what to do then.

In Rust, `take()` moves the element out of a slot and leaves `None` behind.

Both `push` and `pop` work at the end of the vector, where no other element has to move.
That makes them fast, however long the vector is.

### In standard libraries

Rust `Vec::pop` · C++ `pop_back` (returns nothing) · Python `pop`
