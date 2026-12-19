In the topic Operating system, all tasks were equal. But a click of the mouse is more important than a backup. So each task gets a **priority**, and the
one with the highest priority runs first.

There is a danger: as long as there are important tasks, the backup never runs. It **starves**. The cure is called *aging*. A task becomes more important
while it waits:

```text
            priority   waiting     priority + waiting // 10
mouse       5           0           5
music       4          12           5
backup      1          60           7      <--- it is the turn of the backup
```

### Your task

Write `next_task`. Each task is a pair of its priority and its waiting time. Return the index of the task with the greatest value. If several are equal, take the
first one.
