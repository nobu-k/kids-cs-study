What if a program never asks for anything, because it is in an endless loop? Then the kernel would never get a chance. So before it starts a program, it sets a **timer**. When it rings, the processor
jumps back into the kernel, whether the program likes it or not:

```text
add 1        1
jump 0       2
add 1        3        the slice of 3 steps is over: back to the kernel
jump 0
```

All that the program needs to go on later is in `Process`: its position and its value. This is why it does not even notice the interruption.

### Your task

Write `run_slice`. It runs the process for at most `slice` instructions. If there is a system call before, it returns it at once, and otherwise `None`.

### History

Old versions of Windows and macOS had no such timer. One program in an endless loop, and the whole computer had to be restarted.
