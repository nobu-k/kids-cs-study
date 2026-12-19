A machine knows nothing about blocks. So an `if` becomes a list in which one of the two parts is **skipped**:

```text
if x { print 1 } else { print 2 }

load x
skip_if_zero 3        the condition is false: skip "then" and the skip below
push 1
print
skip 2                "then" has finished: skip "otherwise"
push 2
print
```

Each number says how many instructions are skipped.

### Your task

Write the rest of `compile_if`. The code of the two blocks is already there: you need its length.
