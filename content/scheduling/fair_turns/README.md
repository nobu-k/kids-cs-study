Linux asks a simple question: who has had the **least** time so far? This one runs next. Some programs should get more than others, so each has a weight, and the
time is counted differently: for a program with the weight 2, the clock runs half as fast.

```text
weights   1   2         one turn costs 12 / weight

used      0   0         task 0 runs: + 12
         12   0         task 1 runs: + 6
         12   6         task 1 runs: + 6
         12  12         task 0 runs ...

turns     0 1 1 0 1 1 ...       task 1 gets twice as many
```

### Your task

Write `fair_turns`. It returns which task runs in each of the next `count` turns.

### How Linux does it

With thousands of tasks, looking for the smallest value takes too long. So Linux keeps them in a **red-black tree**, a balanced tree like the one that
you know.
