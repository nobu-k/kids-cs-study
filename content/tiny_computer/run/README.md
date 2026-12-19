To run a program, repeat `step` until it says `False`. But what about this one?

```text
0  set 1
1  jump 0
```

It never stops. So our computer gives up after a number of steps.

### Your task

Write `run`. It returns `True` if the program has stopped on its own, and `False` if it needs more than `limit` steps.
(The `stop` itself counts as a step, too.)

The tests run a program that counts down. Press **Step through** to watch your computer while it works.
