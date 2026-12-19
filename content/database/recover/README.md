The power fails, and everything in the memory is lost. Fortunately, the database keeps a diary on the disk, the **log**. It writes
down each change **before** it does anything else, and a `commit` as soon as a transaction is complete:

```text
set      transaction 1   Ana  50
set      transaction 2   Cem  7
set      transaction 1   Ben  70
commit   transaction 1
set      transaction 2   Ana  0
         (power failure)
```

Transaction 1 is complete, so it counts. Transaction 2 is not, so none of its changes may be visible. The result is `Ana = 50` and
`Ben = 70`.

### Your task

Write `recover`. It reads the log and returns the data. The entries are `("set", transaction, key, value)` and
`("commit", transaction)`.
