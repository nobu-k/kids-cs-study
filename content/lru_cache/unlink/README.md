A browser keeps pictures, so that it need not load them again. This is a **cache**. When it is full,
it forgets what has not been used for the longest time: *least recently used*, or **LRU**.

### Model

It must quickly find the value for a key, and know which entry was used least recently. Two data
structures together can do both:

- A **hash map** finds the entry for a key.
- A **list** has the entries in the order in which they were used, the most recent one first.

A used entry has to move from the middle of the list to its beginning. So that it can be taken out
at once, it knows both neighbors. This is a **doubly linked list**:

```text
         next       next       next       next
   ends ------> C ------> A ------> B ------> ends
        <------   <------   <------   <------
        previous  previous  previous  previous
```

`ends` connects both ends to a circle, so that each entry always has two neighbors.

### Your task

Write `unlink`. It takes an entry out of the list, by connecting its two neighbors with each other.
In Python, you get the entry itself. In Rust, you get its index in `self.entries`.
