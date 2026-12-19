Several processes are ready. The kernel takes turns: it begins with the one **after** the last one, and takes the first that is ready.

```text
last = 1
process   0        1        2           3
state     ready    ready    sleeping    ready
                   |        no          yes: 3 is next
```

After the last process, it goes on with 0. If only the last one itself is ready, it runs again. And if nobody is ready, the processor has a break, and saves
electricity.

### Your task

Write `choose`. It returns the index of the next process, or `None` if nobody is ready.

### Other rules

This one is called *round robin*. In the topic Scheduling, there are six others, and you could use any of them here. Nothing else in your kernel would have to change.
