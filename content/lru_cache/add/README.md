Now the cache gets its entries. This section is about a key that is **not in the cache yet**. There are two
cases:

```text
capacity 3, list: A=1, C=3            there is room
add("B", 2)   becomes   B=2, A=1, C=3

capacity 3, list: A=1, C=3, B=2       the cache is full: drop B first
add("D", 4)   becomes   D=4, A=1, C=3
```

The new entry is the most recently used one, so it goes to the beginning of the list.

### Your task

Write `add` (`_add` in Python). It is only called with a key that is not in the cache. Use `drop_oldest`
and `link_first` from the earlier sections.

In Rust, the new `Entry` is created already, but it needs an index. If an entry was dropped, use its place,
otherwise append the new entry to `self.entries`.

### Cost

O(1). It does not matter how large the cache is.
