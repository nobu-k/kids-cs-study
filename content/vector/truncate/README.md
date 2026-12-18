`truncate` shortens the vector to a given length by dropping elements at the end:

```text
before       [ 7 | 5 | 2 | 9 ]     length 4
truncate(1)  [ 7 |   |   |   ]     length 1
```

`truncate(0)` removes all elements. Many libraries call that `clear`.

### Your task

Write `truncate`:

- The slots of the dropped elements must be empty afterwards.
- If the vector is not longer than the given length, nothing happens.
- The capacity stays the same. A vector that was long once often becomes long again, and
  then it does not have to grow.

### In standard libraries

Rust `Vec::truncate`, `clear` · C++ `resize`, `clear` · Python `del v[length:]`, `clear`
