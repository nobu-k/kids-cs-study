`get(key)` returns the value that belongs to a key. Since the key determines the bucket, all other
buckets can be ignored:

```text
get("pig")      bucket_index("pig") is 2

bucket 2        cat: 7, pig: 5
                        found: returns 5
```

### Your task

Write `get`. Two different keys can be in the same bucket, so compare the *keys*, not their hashes.

If the key is not in its bucket, it is not in the map at all. The comment in the code says what to
return then.

### Cost

O(1) on average. For comparison: searching in a vector takes O(n), and binary search in a sorted
vector O(log n).

Press **Measure** to compare the map with a list of entries.

### In standard libraries

Rust `HashMap::get` · C++ `std::unordered_map::find` · Python `d.get(key)`
