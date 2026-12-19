Now the compiler translates an expression into such instructions. Each one leaves exactly **one** value on the stack, its
result. So it is easy to put them together:

```text
2 + 3            push 2,  push 3,  calculate +

(2 + 3) * x      push 2,  push 3,  calculate +,     load x,     calculate *
                 the left side                      right side
```

### Your task

Write `compile_expression`. It returns the list of instructions for an expression: a `Number`, a `Name` or an `Operation`.
(Our compiler does not support functions.)
