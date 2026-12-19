A machine has to pay out an amount with as few coins as possible. It has as many coins of each kind
as it needs.

Most people take the largest coin that fits, then the largest one for the rest, and so on. With the
coins 1, 2, 5, 10, 20 and 50 this works. But suppose there are coins for 1, 3 and 4, and the amount
is 6:

```text
largest first    4 + 1 + 1     3 coins
best             3 + 3         2 coins
```

### The idea

Think about the **last coin**. Suppose you knew the best answers for all smaller amounts already:

```text
amount   0   1   2   3   4   5
coins    0   1   2   1   1   2

6 with a 4 at the end:  the rest is 2, which needs 2 coins     2 + 1 = 3
6 with a 3 at the end:  the rest is 3, which needs 1 coin      1 + 1 = 2    the best
6 with a 1 at the end:  the rest is 5, which needs 2 coins     2 + 1 = 3
```

### Your task

Write `fewest_for`. It gets the answers for all smaller amounts as `fewest`, and returns the answer for
`amount`.

Some amounts are impossible. If there are only coins for 3 and 5, you cannot pay 4. The list contains
`None` for them, and you return `None` if no coin leads to an answer.
