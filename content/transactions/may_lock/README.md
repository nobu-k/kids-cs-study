How can bad mixtures be avoided? Before a transaction uses an item, it takes a **lock**, and keeps it until its end. Others who want a conflicting lock
have to wait.

Two reads are never in conflict. So there are two kinds of locks:

```text
held by others      wanted: read     wanted: write
nothing             yes              yes
read                yes              no
write               no               no
```

### Your task

Write `may_lock`. `locks` contains pairs of a transaction and the kind of its lock, all for the same item. May `transaction` take a lock of this `kind` now?

### Why until the end?

If a transaction released a lock in the middle, others could see data of a half-finished transaction. The rule "first collect locks, then release them" is
called **two-phase locking**.
