Now connect the parts. In each step, the processor

1. **fetches** the instruction at its position,
2. **executes** it,
3. moves on to the next position.

You need not find out which part is responsible. Show the instruction to all of them: `move_data` and `calculate` ignore
what is not for them. The parts of a real processor are connected in a similar way.

### Your task

Write `step`. It executes one instruction of the program, and returns `True`. There is one more instruction: for `stop`,
it changes nothing and returns `False`.
