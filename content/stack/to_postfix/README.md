The previous calculator understands only postfix notation. This section translates the usual
notation into it. Together they form a real calculator.

```text
3 + 4 * 2      becomes   3 4 2 * +
(3 + 4) * 2    becomes   3 4 + 2 *
```

The numbers stay in the same order; only the operators move. When you read the `+` in
`3 + 4 * 2`, you cannot write it down yet, because `4 * 2` has to come first. So operators wait on
a stack. Go through the words from left to right:

- **A number** is written to the result right away.
- **An operator** goes on the stack. But before that, operators on top of the stack that have to
  be calculated first go to the result: those with a higher or the *same* precedence.
- **(** goes on the stack. No operator below it may leave before the bracket is closed.
- **)** sends operators from the stack to the result until the matching `(` is on top. Both
  brackets are dropped.

At the end, the remaining operators go to the result.

### Your task

Write `to_postfix`. The function `precedence` is provided. It returns 0 for `(`, which is less than
for any operator. You can assume that the brackets match.

### Where it is used

This method is known as the *shunting yard algorithm*, because the operators move like railway
cars on a siding. It was invented by Edsger Dijkstra.
