When the cache is full, one entry must go. The list tells you which one: the least recently used
entry is the last one, and `ends` knows it as its previous entry.

```text
        <------ most recently used       least recently used ------>
   ends <---> A <---> C <---> B <---> ends
                              ^
                              this one
```

### Your task

Write `drop_oldest`. The entry has to disappear from **both** data structures. Otherwise the
dictionary would still find it, although it is no longer in the list. This is also the reason why an
entry stores its own key.

In Rust, the method returns the index of the removed entry, because its place in `self.entries` can
be used for the next one. The method is only called if the cache has at least one entry.
