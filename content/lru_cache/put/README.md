`add` is for new keys. But a key can also be in the cache already. Then there must not be a second entry for
it. The old entry gets the new value:

```text
capacity 3, list: A=1, C=3, B=2

put("C", 7)    C is there already:  C=7, A=1, B=2
put("D", 4)    D is new:            `add` does the work
```

### Your task

Write `put`, the method that the users of the cache call. Find out whether the key is known. In both cases,
the entry is the most recently used one afterwards.

### Cost

Each of the methods changes a fixed number of links, however large the cache is. Press **Measure**
to compare it with a cache that keeps its entries in an ordinary list and has to search and shift
them.
