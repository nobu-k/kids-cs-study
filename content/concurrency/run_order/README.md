A program can do several things at once, with **threads**. All threads of a program share its memory. That is useful, and
dangerous: you never know in which order their steps happen.

Two threads execute `counter += 1`. For the processor, these are three steps, and each thread has a register of its own:

```text
read     register = counter
add      register = register + 1
write    counter = register
```

In real life, the order is different every time you run the program. That makes such bugs very hard to find. So you write a
**simulation**, in which you choose the order.

### Your task

Write the body of the loop in `run_order`. The list `order` says whose turn it is: thread 0 or thread 1. For example,
`[0, 0, 0, 1, 1, 1]` means that thread 0 does all of its steps first.

The next step of this thread is already in the variable `step`.
