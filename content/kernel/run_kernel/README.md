All parts are ready. The kernel repeats the same round again and again, until all processes have ended:

```text
1. wake up whoever has slept long enough
2. choose the next process
3. run it for a slice of 4 instructions
4. serve its system call, if it has made one
5. the time goes on by 1
```

If nobody is ready, only the time goes on.

### Your task

Write the middle of `run_kernel`: the steps 2 to 4. Then look at the output: the numbers of the programs are mixed, although each program is simple and knows nothing about the
others.

### You have built an operating system

A tiny one, but with the real ideas: processes, time slices, system calls, sleeping and scheduling. What is missing is the protection of the memory, files, and devices. You have written all of
them in the other topics of this part.
