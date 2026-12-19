In the last section, program 1 needs only one unit of time. But it has to wait behind a long one. At a checkout in the
supermarket, you would let somebody with a single item go first:

```text
order 0, 1, 2     finished at 5, 6, 8     on average 6.3
order 1, 2, 0     finished at 1, 3, 8     on average 4.0
```

The processor does the same work, and the last program finishes at the same time. But on average, the programs are ready
much sooner.

### Your task

Write `shortest_first`. It returns the **numbers of the programs** in the order in which they should run. If two of them
take equally long, the one with the smaller number goes first.
