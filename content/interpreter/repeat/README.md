It would be nice to write this:

```text
repeat 3 {
    print 7
}
```

You could add a new case to the interpreter. But there is a smarter way: **translate** it into something that the language
already knows.

```text
left = 3
while left > 0 {
    print 7
    left = left - 1
}
```

### Your task

Write `repeat`. It gets the count, which is an expression, and the body. It returns a block with the two statements that do
the same. Use the name `left` for the variable.
