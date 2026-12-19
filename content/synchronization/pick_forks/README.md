Five philosophers sit around a table. Between two plates, there is one fork, and everybody needs two to eat. All of them take the left one first, at the same time. Now every fork is taken,
and everybody waits for the right one. Forever.

```text
philosopher    0      1      2      3      4
forks         0, 1   1, 2   2, 3   3, 4   4, 0
```

A simple rule prevents it: **always take the fork with the smaller number first**. The philosopher 4 takes 0 before 4. Then it is impossible that everybody holds one
and waits for the next, because a circle of waiting would need somebody who goes down.

### Your task

Write `pick_forks`. It returns the two forks of a philosopher in the order in which they should be taken.

### In real programs

Forks are locks. If all threads take their locks in the same order, there is no deadlock. Large programs write this order down, and check it automatically.
