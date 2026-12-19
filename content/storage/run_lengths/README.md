In a column, all values are of the same kind, and often many neighbors are equal, above all if the table is sorted. Why store a value a thousand
times?

```text
novel novel novel poem novel novel
(novel, 3)  (poem, 1)  (novel, 2)
```

This is **run-length encoding**. A column with a million countries, sorted, shrinks to about 200 pairs. And the database can count without
unpacking: how many novels are there? 3 + 2.

### Your task

Write `run_lengths`. It returns pairs of a value and how often it follows itself.
