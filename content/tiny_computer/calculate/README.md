The second part of the processor is the *arithmetic unit*. You know from the last chapter what is inside: an adder. It
takes one number from the register and one from the memory, and puts the result into the register:

```text
add 3         register = register + memory[3]
subtract 3    register = register - memory[3]
```

So this is how the computer calculates `c = a + b`, if `a`, `b` and `c` are at the addresses 0, 1 and 2:

```text
load 0
add 1
store 2
```

### Your task

Write `calculate`. It executes `add` and `subtract`, and ignores all other instructions.
