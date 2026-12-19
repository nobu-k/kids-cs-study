A program is a list of instructions, and the processor remembers its **position** in it. Usually, it goes on with the
next instruction. Two instructions change that:

```text
jump 5            go on at position 5
jump_if_zero 5    go on at position 5 if the register is 0, otherwise with the next one
```

That is all that a processor needs for loops and for decisions. Every `if` and every `while` in your programs becomes
such jumps.

### Your task

Write `next_position`. It **returns** the position of the instruction that comes after this one. It does not change
anything.
