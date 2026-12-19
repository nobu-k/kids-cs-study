The operating system does not know whether a program is a text editor, which needs a millisecond now and then, or a calculation that takes an hour. But it can
**watch**. Whoever uses up the whole time slice goes to a lower level:

```text
level 0    slice 1     everybody begins here. Short tasks are finished at once
level 1    slice 2
level 2    slice 4     long tasks end up here. They get longer slices, but run only
                       if the levels above are empty
```

So short tasks finish quickly, and nobody had to say which ones are short.

### Your task

Write the loop of `finish_order`. `times[i]` is how long the task `i` needs. Return the tasks in the order in which they finish.

### In real systems

Now and then, all tasks return to the top. Otherwise, a program that changes its behavior would be stuck at the bottom.
