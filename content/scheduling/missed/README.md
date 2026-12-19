For an airbag or a pacemaker, "fast on average" is worthless. Each task has a **deadline**, and a result that comes too late is a wrong result. This is called a
*real-time system*.

The best rule is easy: do the task with the **earliest deadline** first.

```text
task           needs   deadline
airbag         2       3             0 - 2    in time
brakes         3       6             2 - 5    in time
radio          4       10            5 - 9    in time
```

If this order does not work, no other one works either. So a car maker can calculate *before* the first drive whether the computer is fast enough.

### Your task

Write `missed`. Each task is a pair of the time that it needs and its deadline. All of them begin to wait at the time 0. Return how many deadlines are missed
with this rule.
