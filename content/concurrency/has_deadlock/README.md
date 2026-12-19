With several locks, something new can happen:

```text
thread 0:  lock 0   lock 1   unlock 1   unlock 0
thread 1:  lock 1   lock 0   unlock 0   unlock 1
```

If each thread has got its first lock, both wait for the other one, forever. You know this from the last chapter: a
**deadlock**. But it does not happen in every order! With luck, thread 0 gets both locks before thread 1 begins.

### Your task

Write `has_deadlock`. A step is a pair like `("lock", 0)`. The provided function `try_step` executes one, and returns whether
it was possible. Repeat the order in rounds. If nobody could do anything in a whole round, it is a deadlock.

The list `left` contains the steps that each thread still has to do.
