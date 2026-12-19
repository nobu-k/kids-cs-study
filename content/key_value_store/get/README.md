Each time the memory is full, another table is written. After some time, there are many, and a key can be in several of them. Which one is right? The
**newest**.

Tables are never changed. So how can something be deleted? The store writes a special value, a **tombstone**: "this key is gone". Here, it is `None`.

```text
memory      color: blue
table 2     size: None                 deleted
table 1     color: red    size: 10     old values

get("color")   blue, found at once
get("size")    nothing: the tombstone is newer than 10
```

### Your task

Write `get`. `tables` are maps, from the newest to the oldest. Return the current value, or `None` if the key was deleted or never existed.
