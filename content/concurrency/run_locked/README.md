Each thread now has five steps:

```text
lock   read   add   write   unlock
```

If a thread wants the lock but another one has it, the thread has to **wait**: its turn passes, and it tries again the next
time.

### Your task

Complete the loop of `run_locked`, so that `lock` and `unlock` do their work. Everything else is provided: the order is
repeated until both threads have finished, and a thread that does not wait goes on to its next step.

The last test runs the threads in every order. The result must always be 2.
