The last calculator understands only postfix notation. The next two sections translate the usual
notation into it. Together, they form a real calculator. This section begins without brackets:

```text
3 + 4 * 2      becomes   3 4 2 * +
3 * 4 + 2      becomes   3 4 * 2 +
```

The numbers stay in the same order; only the operators move. When you read the `+` in `3 + 4 * 2`,
you cannot write it down yet, because `4 * 2` has to come first. So operators **wait on a stack**. Go
through the words from left to right:

- **A number** is written to the result right away.
- **An operator** goes on the stack. But before that, operators on top of the stack that have to
  be calculated first go to the result: those with a higher or the *same* precedence.

At the end, the remaining operators go to the result.

### Your task

Write `simple_to_postfix`. The function `precedence` is provided: it returns 2 for `*`, and 1 for `+` and
`-`.
