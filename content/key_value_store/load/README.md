A **key-value store** is the simplest database: `set` a value for a key, `get` it, `delete` it. Redis, LevelDB and RocksDB work like this. In this
topic, you build one step by step.

Changing something in the middle of a file is slow and dangerous. So the store only **appends** a line to a file, the log:

```text
set color red
set size 10
set color blue       the newest line counts
delete size
```

When the program starts, it reads the log from the beginning. Then it knows all values.

### Your task

Write `load`. It returns the pairs of keys and values after all lines. Deleting a key that does not exist changes nothing.

### The plan

The memory is too small for everything, so you will write sorted tables to the disk, search in them, merge them, and skip most of them with a filter.
