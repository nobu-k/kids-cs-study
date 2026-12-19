You climb a staircase, and with each stride you take either one or two steps. In how many different
ways can you reach the top?

```text
3 steps:   1 + 1 + 1     1 + 2     2 + 1          3 ways
```

Think about your **last** stride. If it was a single step, you came from step n - 1. If it was a
double step, you came from step n - 2. There is no other possibility, so

```text
ways(n) = ways(n - 1) + ways(n - 2)
```

A rule like this is the beginning of every program in this topic: the answer for a problem follows from the
answers for **smaller problems** of the same kind.

### Your task

Write `climb_with_recursion`, just as the rule says. For 0 steps there is one way: do nothing. For 1 step,
there is also only one.

### Cost

Press **Measure** when your code passes the tests. Each additional step makes it about 1.6 times as slow.
That sounds harmless, but it is exponential: 50 steps more take over 10 billion times as long. The next section
shows why, and what helps.
