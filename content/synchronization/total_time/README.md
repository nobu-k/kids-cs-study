A weather forecast calculates the next minute for the whole world. The map is divided among many threads. But nobody may begin with the next minute before **all** have finished this one,
because they need the values of their neighbors.

So there is a meeting point after each phase, a **barrier**:

```text
thread 0   ====        |  ======    |
thread 1   ==          |  ===       |
thread 2   ========    |  ==        |
                    barrier      barrier
           8           +  6           = 14
```

### Your task

Write `total_time`. `phases` contains the times of all threads for each phase. How long does it take until everybody has passed the last barrier?

### What to do about it

One slow thread wastes the time of all the others. So give everybody the same amount of **work**, not the same size of the map: over a storm, there is more to calculate.
