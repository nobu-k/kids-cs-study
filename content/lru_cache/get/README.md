`get` looks up a key. The dictionary finds the entry at once. But that is not all: the entry has
just been **used**, so now it is the most recently used one.

```text
list: C=3, A=1, B=2

get("A")    returns 1, and the list is A=1, C=3, B=2
get("X")    returns None, and the list does not change
```

### Your task

Write `get`. If the key is not in the cache, return `None`. Otherwise move its entry to the
beginning of the list and return the value.

### Cost

Finding an entry in the dictionary is O(1) on average, and so is moving it. It does not matter how
many entries the cache has.
