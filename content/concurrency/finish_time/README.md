The most important reason for threads is speed: today's processors have many **cores**, and each can work on something else.

A simple way to share the work is a list of tasks. Whenever a worker is free, it takes the next task:

```text
tasks      3  2  4  1  2         two workers

worker 0   3 3 3 1 2 2
worker 1   2 2 4 4 4 4           finished after 6 instead of 12
```

### Your task

Write `finish_time`. It returns when all tasks are done. If several workers are free at the same time, take any of them.
