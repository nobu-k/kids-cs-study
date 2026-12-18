Sometimes you need everything that is in a map. `keys` goes through all buckets and collects the
keys:

```text
bucket 0
bucket 1   dog: 1
bucket 2   cat: 7
bucket 3   ant: 5, cow: 3

keys()     dog, cat, ant, cow
```

The keys appear neither in alphabetical order nor in the order in which they were added. It depends
on their hashes, and it can change when the map grows. Never rely on it.

### Your task

Write `keys`. Some buckets may be empty, and some may have several entries.

### Cost

O(n + b) for n entries and b buckets, because empty buckets have to be visited, too.

### In standard libraries

Rust `HashMap::keys` · C++ iterates over the whole map · Python `d.keys()`. Python dictionaries are
special: they remember the order in which the keys were added.

If you need the keys in sorted order, a search tree is the better choice. There is a topic about it.
