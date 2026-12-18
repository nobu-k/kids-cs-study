`remove(key)` deletes the entry of a key and returns its value:

```text
before           bucket 3   ant: 5, cow: 3
remove("ant")    bucket 3   cow: 3                returns 5
```

### Your task

Write `remove`. Finding the entry works as in `get`, but you also need its position in the bucket.
Buckets are vectors of the standard library, so you can use their methods, e.g. `del bucket[i]` in
Python and `remove(i)` or `swap_remove(i)` in Rust.

Do not forget the number of entries. If the key is not in the map, nothing changes.

### Cost

O(1) on average. The map keeps its number of buckets, even if it becomes empty.

### In standard libraries

Rust `HashMap::remove` · C++ `std::unordered_map::erase` · Python `d.pop(key, None)`
