An automaton cannot write anything down. In 1936, Alan Turing gave it a **tape**: an endless row of cells, and the machine can
read a cell, write into it, and move one step to the left or to the right.

```text
state    reads    writes    moves    next state
a        0        1         +1       a
a        1        0         +1       a             turns every bit around

tape     1 0 1 _ _        the machine stops, because there is no rule for _ in state a
```

Nobody has ever found a computer that can calculate **more** than this machine.

### Your task

Write `step`. `rules` maps a pair `(state, symbol)` to what the machine does: `(symbol to write, move, next state)`. If there
is no rule, change nothing and return `False`. Otherwise return `True`.
