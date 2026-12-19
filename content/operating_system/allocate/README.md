The memory is shared, too. The operating system remembers which parts are free, as a list of **holes**, each with its first
address and its size:

```text
holes        (10, 5)  (30, 20)  (70, 8)

allocate 12  ->  30            the first hole is too small, the second one fits
holes        (10, 5)  (42, 8)  (70, 8)
```

This rule is called **first fit**.

### Your task

Write `allocate`. It returns the address of the new place, and changes the list of holes. If a hole is used up completely, it
disappears. If no hole is large enough, it returns `None`.
