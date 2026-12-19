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

### Why recursion is a bad idea here

You could write this as a function that calls itself twice. The result would be right, but for 50
steps you would wait for a very long time. The function solves the same small problems again and
again: `ways(50)` asks for `ways(48)` itself, and `ways(49)` asks for it, too. The number of calls
explodes.

### Algorithm

Go the other way round. Begin with the smallest staircase and work your way up. When you need the
two previous answers, you have them already. This idea is called **dynamic programming**: fill in a
table, so that each answer follows from earlier ones, and calculate each of them only once.

```text
steps   0   1   2   3   4   5
ways    1   1   2   3   5   8
```

### Your task

Write `climb_stairs`. For 0 steps there is one way: do nothing. Press **Measure** when your code
passes the tests, and compare it with the recursive function.
