When the memory is full, the store writes all pairs to a new file, **sorted by the key**. A file like this is never changed again. It is called a
*sorted string table*.

An index for all keys would need a lot of memory. But the table is sorted! So it is enough to know **every hundredth** key. Here, it is every third one:

```text
position   0     1     2     3     4     5     6
key        ant   bee   cat   cow   dog   eel   fox

index      (ant, 0)          (cow, 3)          (fox, 6)
```

`dog` must be between `cow` and `fox`. So only the rows 3 to 5 have to be read.

### Your task

Write `sparse_index`. It returns the key and the position of every `step`-th row, beginning with the first one.
