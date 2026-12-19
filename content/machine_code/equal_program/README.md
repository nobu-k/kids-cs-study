The tiny computer from the last chapter works. Now you are its programmer, and you write in its own language, the
**machine code**. It has one register, and these instructions:

```text
set 7       register = 7              add 3            register = register + memory[3]
load 3      register = memory[3]      subtract 3       register = register - memory[3]
store 3     memory[3] = register      jump 5           go on at position 5
print       print the register        jump_if_zero 5   the same, but only if register = 0
                                      stop
```

### Your task

Write `equal_program`. It returns a program that prints **1** if the numbers at the addresses 0 and 1 are equal, and **0**
if they are not.

Return a list of pairs, for example `[("load", 0), ("stop", 0)]`. Number the lines on a piece of paper: the jumps need the
positions.
