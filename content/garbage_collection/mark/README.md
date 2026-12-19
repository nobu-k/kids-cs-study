In Python, you create lists and objects, but you never delete them. Still, the memory does not become full. The language
finds out which objects nobody needs anymore, and reuses their memory. This is called **garbage collection**.

An object is still needed if the program can **reach** it: a variable refers to it, or an object that is needed itself does.

```text
variable -> 1 -> 2        1, 2 and 3 are needed
            |
            v
            3             4 -> 3    4 is garbage: nothing leads to it
```

### Your task

Write `mark`. It returns the set of all objects that can be reached from the roots.
