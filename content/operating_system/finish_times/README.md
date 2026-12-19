Your computer runs hundreds of programs, but it has only a few processors. The **operating system** decides who may use
them. This part of it is called the **scheduler**.

The simplest rule: the programs stand in a queue, and each one runs until it has finished.

```text
program      0   1   2
duration     5   1   2

time     0    5 6  8
         00000122
```

### Your task

Write `finish_times`. It gets the durations of the programs in the order of the queue, and returns the time at which
each one has finished. Here, it is `[5, 6, 8]`.
