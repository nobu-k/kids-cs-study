Now the translation learns about brackets:

```text
(3 + 4) * 2    becomes   3 4 + 2 *
```

In the result, there are no brackets. The order of the operators says the same. There are two new cases:

- **(** goes on the stack. It is like a wall: no operator below it may leave before the bracket is
  closed.
- **)** sends operators from the stack to the result until the matching `(` is on top. Both
  brackets are dropped.

### Your task

The code of the last section is there already. Add the two cases to `to_postfix`. You can assume that the
brackets match.

Nothing else has to change. `precedence` returns 0 for `(`, which is less than for any operator. So an
operator never moves the `(` to the result.

### Where it is used

This method is known as the *shunting yard algorithm*, because the operators move like railway
cars on a siding. It was invented by Edsger Dijkstra.
