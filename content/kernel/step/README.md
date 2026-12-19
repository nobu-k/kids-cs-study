The **kernel** is the innermost part of an operating system. It runs your programs, but never gives them full control. In this topic, you build a small one, which runs several programs
at the same time.

A program may calculate on its own. Everything else, like printing, is forbidden: it has to **ask the kernel** with a system call.

```text
add 3          the program does it alone
call print     the program stops, and the kernel takes over
add -1
jump 1         back to 1, if the value is not 0
```

### Your task

Write `step`. It executes the next instruction of a process. For a system call, it returns what the program wants, and otherwise `None`.

### The plan

Run a program for a short time, serve its calls, let it sleep and wake it up, choose the next one, and then connect everything.
