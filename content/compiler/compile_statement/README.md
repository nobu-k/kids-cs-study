The code for a statement puts its values on the stack, uses them, and leaves **nothing** behind:

```text
x = y + 1        load y,  push 1,  calculate +,  store x
print x * 2      load x,  push 2,  calculate *,  print
```

So the code of a block is simply the code of its statements, one after the other. The provided function `compile_block`
does that.

### Your task

Write the cases `Set` and `Print` in `compile_statement`.
