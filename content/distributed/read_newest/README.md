You store a new value on three of five computers. The other two are too slow, so you do not wait for them. Later, somebody reads the
value. How many computers do they have to ask?

```text
computer      A   B   C   D   E
version       2   2   2   1   1

ask D, E      both have the old version!
ask C, D, E   at least one of them has the new one
```

Three were written and three are read. `3 + 3` is **more than 5**, so both groups share at least one computer. And the version says which
answer is the newest.

### Your task

Write `read_newest`. The answers are pairs of a version and a value. `written` is the number of computers that had stored the newest
value. If it is not certain that one of them has answered, return `None`.
