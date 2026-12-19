X takes the first cell, O the second one, and X the third one. Or X begins with the third cell, O
takes the second one, and X the first one. The games are different, but the **board is the same**.
And what happens next does not depend on how the board came about.

```text
X . .  -->  X O .  -->  X O X
                                  the same board
. . X  -->  . O X  -->  X O X
```

The function of the last section does the whole work again each time. From the empty board, it makes
549,946 calls. But there are only **5,478** different boards!

### Data structure

Write every result down: a **hash map** with the board as the key and its outcome as the value.
Before you calculate something, look whether you know it already. This method is called
**memoization**, and it is the basis of *dynamic programming*.

It works here because the result depends on nothing but the board.

### Your task

`outcome_with_memory` does the same as `outcome`, and passes a hash map `memory` on to all calls. But it does
not use it yet. Two things are missing:

1. At the beginning: if the board is in the memory, return the value from there.
2. At the end: store the result in the memory before you return it.

### Cost

Each board is calculated only once. The last test asks for the outcome of the empty board. The
answer is 0: if nobody makes a mistake, tic-tac-toe always ends with a draw.

Press **Measure** to compare both functions. Each additional empty cell makes a big difference
without the memory.
