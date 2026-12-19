You buy the seat 12, and somebody else does the same at the same time. Each purchase is a **transaction**: several steps that belong together. The database
mixes the steps of many transactions, because waiting for each other would be slow.

When is that dangerous? Only if two steps are in **conflict**, so that their order matters:

```text
1 reads  seat 12      2 reads  seat 12       no conflict: both see the same
1 reads  seat 12      2 writes seat 12       conflict: does 1 see the old or the new value?
1 writes seat 12      2 writes seat 12       conflict: whose value stays?
1 writes seat 12      2 writes seat 13       no conflict: different items
```

### Your task

Write `conflict`. It returns whether two steps are in conflict. Two steps of the **same** transaction never are.

### The goal

In this topic, you find out whether a mixture of transactions is harmless, how locks prevent the bad ones, and how databases manage without waiting.
