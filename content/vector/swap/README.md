Many algorithms reorder a vector by exchanging two elements at a time. `swap` does just that:

```text
index        0   1   2   3
before     [ 7 | 5 | 2 | 9 ]
swap(0, 2) [ 2 | 5 | 7 | 9 ]
```

### Your task

Write `swap`. The checks of the indices are provided.

If you copy the second element into the first slot right away, the first element is lost. So
put it somewhere safe before you overwrite its slot. (Python can also assign two things at
once: `a, b = b, a`.)

In Rust, use `take()` to move elements out of their slots. Both indices may be the same; then
nothing changes.

### In standard libraries

Rust `swap(i, j)` · C++ `std::swap(v[i], v[j])` · Python `v[i], v[j] = v[j], v[i]`
