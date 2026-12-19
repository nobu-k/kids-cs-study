Now the cache gets its entries. There are three cases:

```text
capacity 3, list: A=1, C=3, B=2

put("C", 7)    C is there already: A, C, B  becomes  C=7, A=1, B=2
put("D", 4)    D is new, but the cache is full: drop B, then D=4, A=1, C=3
```

If the key is new and there is still room, nothing has to be dropped.

### Your task

Write `put`. In every case, the entry is the most recently used one afterwards.

In Rust, a new entry needs an index. If an entry was dropped, use its place, otherwise append the
new entry to `self.entries`.

### Cost

Each of the methods changes a fixed number of links, however large the cache is. Press **Measure**
to compare it with a cache that keeps its entries in an ordinary list and has to search and shift
them.
