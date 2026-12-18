`push` adds one element. `extend` adds all elements of another sequence, in the same order:

```text
before          [ 7 | 5 |   |   ]     length 2
extend([2, 9])  [ 7 | 5 | 2 | 9 ]     length 4
```

### Your task

Write `extend`. You do not have to touch the buffer this time: build it from a method that
you already have. That keeps the code short, and the tricky part, growing the buffer, stays
in one place.

In Rust, `values` is anything that a `for` loop can go through. The same is true in Python.

### In standard libraries

Rust `Vec::extend` · C++ `insert(end, first, last)`, `append_range` · Python `extend`

They grow the buffer at most once if they know the number of new elements in advance.
