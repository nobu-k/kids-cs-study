A machine has to pay out an amount with as few coins as possible. It has as many coins of each kind
as it needs.

Most people take the largest coin that fits, then the largest one for the rest, and so on. With the
coins 1, 2, 5, 10, 20 and 50 this works. But suppose there are coins for 1, 3 and 4, and the amount
is 6:

```text
largest first    4 + 1 + 1     3 coins
best             3 + 3         2 coins
```

### Algorithm

Again, think about the last coin. If it is a 4, the rest is 2. If it is a 3, the rest is 3. If it is
a 1, the rest is 5. Suppose you knew the best solution for each of these smaller amounts. Then you
would take the smallest number and add 1, for the last coin.

So fill in a table for *all* amounts, beginning with 0:

```text
amount   0   1   2   3   4   5   6
coins    0   1   2   1   1   2   2
                 ^   ^       ^      6: the best of these three, plus 1
```

Some amounts may be impossible. If there are only coins for 3 and 5, you cannot pay 4. The table
contains `None` for them.

### Your task

Write `fewest_coins`. It returns the whole table, for the amounts from 0 up to and including
`amount`. The next section needs it to find out *which* coins to take.
