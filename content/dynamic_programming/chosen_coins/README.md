The table says that the amount 6 needs two coins. But the customer wants the coins, not their
number. You could store them in the table. There is no need to: the table contains enough to find
them again.

### Algorithm

Begin at the end. The amount 6 needs 2 coins. So there must be a coin that leads to an amount that
needs 1 coin:

```text
amount   0   1   2   3   4   5   6
coins    0   1   2   1   1   2   2

6 - 1 = 5 needs 2 coins         no
6 - 3 = 3 needs 1 coin          yes, so take the 3, and go on with the amount 3
```

Do the same for the amount 3, until you arrive at 0. This step back through the table is typical for
dynamic programming: first the table, then the way that leads to its last entry.

### Your task

Write `chosen_coins`. It gets the table as `fewest`. Return the list of the coins in the order in
which you find them, or `None` if it is impossible to pay the amount. If several coins are possible,
take the one that comes first in `coins`.
