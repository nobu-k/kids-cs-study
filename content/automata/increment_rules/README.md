Now write a program for this machine. It has no instructions, only rules. The tape contains a number in binary, and the
machine should **add 1**:

```text
1 0 1 1   ->   1 1 0 0          11 + 1 = 12
1 1 1     ->   1 0 0 0          7 + 1 = 8
```

The machine begins at the first digit in the state `"a"`. It stops when there is no rule for the state and the symbol.

### Your task

Return the rules. They have the form `(state, symbol): (symbol to write, move, next state)`. You need two states with three
rules each.
