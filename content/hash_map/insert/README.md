`insert(key, value)` stores a value for a key. A key can be in the map only once. If it is there
already, its value is replaced:

```text
insert("cat", 7)    bucket 2   cat: 7
insert("pig", 5)    bucket 2   cat: 7, pig: 5       the same bucket, another key
insert("cat", 8)    bucket 2   cat: 8, pig: 5       the same key again
```

### Your task

Write `insert`. `bucket_index(key)` (`_bucket_index` in Python) returns the index of the right
bucket; it uses your hash function. Look through this bucket:

- If it has an entry with the key, replace the value. Nothing else changes.
- Otherwise add an entry at the end of the bucket and count it.

The map should not have more entries than buckets, or the buckets get long. So if there are as many
entries as buckets *before you add one*, call `grow` (`_grow` in Python), which is provided for now.
It changes the number of buckets. What does that mean for the index you calculated before?

In Rust, the map has its own copy of the key: `key.to_string()`.

### Cost

O(1) on average: there is one entry per bucket or less, so only very few keys have to be compared.
If all keys landed in the same bucket, it would be O(n).

### In standard libraries

Rust `HashMap::insert` · C++ `std::unordered_map::insert_or_assign` · Python `d[key] = value`
