A program has made a system call. It is not running anymore, the kernel is. It looks at the wish, and does what is necessary:

```text
print        the value goes to the output
sleep 3      the process does nothing until the time now + 3
exit         the process has ended, and never runs again
```

A sleeping process does not take any time of the processor. It is just a note in the table of the kernel: "wake it up at 17".

### Your task

Write `serve`. `now` is the current time, and `output` the list of everything that was printed.

### Real kernels

Linux has about 400 system calls: open a file, read, write, start a process, send something over the network. Everything that you see a computer do goes through one of them.
