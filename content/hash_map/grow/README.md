The more entries there are per bucket, the longer it takes to look through one. So when there are as
many entries as buckets, the map doubles the number of buckets.

The index of a bucket is the *remainder* of the hash and the number of buckets. With another number
of buckets, the same key usually belongs somewhere else:

```text
                hash      4 buckets        8 buckets
"cat"           98262     bucket 2         bucket 6
"ant"           96743     bucket 3         bucket 7
"cow"           98699     bucket 3         bucket 3
```

If the entries stayed where they are, `get("cat")` would look into bucket 6 and find nothing.

### Your task

Write `grow` (`_grow` in Python). Replace the buckets by twice as many empty ones, then put each
entry of the old buckets into the bucket in which it belongs now. `bucket_index` (`_bucket_index`)
always calculates with the current number of buckets.

In Rust, `empty_buckets(count)` creates buckets, and `std::mem::replace(&mut self.buckets, new)`
stores the new buckets and returns the old ones.

### Cost

O(n), because every entry moves. As in the vector, this becomes rarer and rarer when the number of
buckets doubles, so `insert` takes constant time on average.

### In standard libraries

The number of entries per bucket is called the *load factor*. C++ `std::unordered_map` allows up to
1 by default, like our map. Rust and Python store the entries without separate buckets, so they have
to grow earlier.
