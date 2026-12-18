When all slots are in use, the queue needs a larger buffer, like a vector. But copying slot by slot
would go wrong here. Suppose the elements are 7, 2, 9, 5, and they wrap around:

```text
before                [ 9 | 5 | 7 | 2 ]                     front 2
copied slot by slot   [ 9 | 5 | 7 | 2 |   |   |   |   ]     wrong: after 2 comes an empty slot
grow()                [ 7 | 2 | 9 | 5 |   |   |   |   ]     front 0
```

Slot 0 no longer follows slot 3, because the ring is longer now. So the elements have to be copied
in the order of the *queue*, beginning with the first one.

### Your task

Write `grow` (`_grow` in Python). It doubles the capacity and puts the first element into slot 0,
the second one into slot 1, and so on. Do not forget to update `front`.

In which slot of the old buffer is the element number `i`? You used the same calculation in
`enqueue`.

To create a buffer, use `RawArray(size)` in Python and `allocate(size)` in Rust.

### Cost

O(n), but since the capacity doubles, it happens so rarely that `enqueue` still takes constant time
on average.
