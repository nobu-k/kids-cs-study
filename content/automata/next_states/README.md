The function `matches` tries one possibility after the other. With an unlucky pattern, this takes forever. There is a
better way: follow **all** possibilities at the same time.

In this automaton, the character `0` leads from `a` to two states. It accepts texts that end with `01`:

```text
state    character    next states
a        0            a, b            b means: "this 0 could be the last but one"
a        1            a
b        1            c               says yes in: c
```

Instead of a single finger, you now have several: a **set** of states. A finger without a way to go disappears.

### Your task

Write `next_states`. It returns the set of all states that can be reached from the current ones with this character. The
function below uses it for a whole text.
