A browser keeps pictures that it has loaded, so that it need not load them again. This is a
**cache**. Its room is limited. When it is full, something has to go. A good rule is to forget what
has not been used for the longest time: *least recently used*, or **LRU**.

### Model

A cache has to do two things quickly: find the value for a key, and know which entry was used least
recently. No data structure that you know can do both. But two of them together can:

- A **hash map** finds the entry for a key.
- A **list** has the entries in the order in which they were used. The most recently used one comes
  first.

When an entry is used, it has to move from the middle of the list to its beginning. In an ordinary
linked list, you cannot take out an entry without searching for the one before it. So each entry
knows both neighbors here. This is called a **doubly linked list**:

```text
         next       next       next       next
   ends ------> C ------> A ------> B ------> ends
        <------   <------   <------   <------
        previous  previous  previous  previous
```

The special entry `ends` connects both ends to a circle. Thanks to it, each entry always has two
neighbors, and you need not treat the first and the last one differently.

### Your task

Write `unlink`. It takes an entry out of the list, by connecting its two neighbors with each other.
In Python, you get the entry itself. In Rust, you get its index in `self.entries`, because two
entries that own each other are not possible there.
