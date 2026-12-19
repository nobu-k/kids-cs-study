An interpreter walks through the tree of a program again and again. Faster languages do this only once: a **compiler**
translates the tree into simple instructions for a machine.

Our machine is simple as well. It keeps intermediate results on a **stack**. This is `(2 + 3) * 4`:

```text
instruction       stack
push 2            2
push 3            2 3
calculate +       5
push 4            5 4
calculate *       20
```

The instructions need no brackets. Their order says it all. The machines inside Python, Java and WebAssembly work like
this.

### Your task

Write `calculate`. It executes a list of `push` and `calculate` instructions, and returns the value that is left on the stack.
