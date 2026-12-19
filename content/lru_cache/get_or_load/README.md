The cache is finished. This is how programs use it: they ask for a value, and if the cache does not
have it, they get it in a slow way and store it for the next time. Let the cache do that itself.

```text
get_or_load("cat.png", load)    not there: call load("cat.png"), store the result, return it
get_or_load("cat.png", load)    there: return it at once, without calling load
```

### Your task

Write `get_or_load`. `load` is a function that gets the key and returns its value. Call it only if
it is necessary.

### In standard libraries

Python has exactly this cache ready-made: if you write `@functools.lru_cache(maxsize=100)` above a
function, Python remembers its last 100 results. The same idea is everywhere in a computer: the
processor, the operating system, databases and browsers all keep what was used recently, because it
is likely to be used again.
