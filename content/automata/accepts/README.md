How simple can a machine be and still do something useful? An **automaton** only has a few **states**. It reads a text
character by character, and each one leads it to the next state. At the end, some states mean "yes", and all others "no".

This one finds out whether a text of zeros and ones contains an **even number of ones**:

```text
state    character    next state
even     0            even                begins in: even
even     1            odd                 says yes in: even
odd      0            odd
odd      1            even
```

### Your task

Write `accepts`. The table is a dictionary: its keys are pairs like `("even", "1")`, and its values are the next states.
Return whether the last state is in `accepting`.
