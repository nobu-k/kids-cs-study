```text
if x > 10 {
    print 1
} else {
    print 2
}
```

An `If` has a `condition` and two blocks: `then` and `otherwise`. If there is no `else`, the second block is simply empty,
so you need not care about that.

Our language has only numbers. A comparison returns **1** for true and **0** for false.

### Your task

Write `run_if`. It executes the right block.

It looks as if something is missing here: the blocks can contain other `if`s, or loops. But `run_block` calls `execute`,
and `execute` calls `run_if`. The recursion does it all.
