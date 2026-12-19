The main parts of a computer are a **processor** and a **memory**. The memory is a long list of numbers. The
processor has a place for a single number, the **register**, and executes one simple **instruction** after the other.

Our computer has four instructions that move numbers:

```text
set 7       register = 7
load 3      register = memory[3]
store 3     memory[3] = register
print       adds the register to the output
```

An instruction consists of a name and a number. For `print`, the number does not matter.

### Your task

Write `move_data`. It executes one of these four instructions. If it gets another name, it does nothing: that one is a
job for another part of the processor.

Open the folded code to see the fields of the computer.
