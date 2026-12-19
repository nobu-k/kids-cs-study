After the body of a loop, the machine has to evaluate the condition again. So the last instruction goes **back**, with a
negative number:

```text
while x { x = x - 1 }

load x             ^        back to here
skip_if_zero 5     |        the condition is false: leave the loop
load x             |
push 1             |
calculate -        |
store x            |
skip -7            |        7 instructions back, counted from the next one
```

When the machine reads an instruction, its position moves on to the next one. That is why the `skip` counts itself, too.

### Your task

Write the rest of `compile_while`.
