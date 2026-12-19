An expression has a value. A **statement** does something instead: it changes a variable, or it prints a number.

```text
x = 3 + 4         Set("x", 3 + 4)
print x           Print(x)
```

A program is a list of statements, and the provided function `run_block` executes them one after the other.

### Your task

Write the two cases `Set` and `Print` in `execute`. A printed number is added to the list `state.output`.

After that, your language can run programs without loops and decisions. Both will follow in the next sections.
