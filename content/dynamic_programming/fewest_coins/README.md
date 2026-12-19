With the memo, you began with the whole amount and asked for smaller ones. Now go the other way around, with
a **loop**: begin with the smallest amount, and write each answer into a **table**. When you get to an amount,
all smaller ones are there already, just as `fewest_for` needs them.

```text
amount   0   1   2   3   4   5   6
coins    0   1   2   1   1   2   2
                 ^   ^       ^      6: the best of these three, plus 1
```

The amount 0 needs no coins. That is where the table begins.

### Your task

Write `fewest_coins`. It returns the whole table, for the amounts from 0 up to and including
`amount`. A later section needs it to find out *which* coins to take.

### Cost

O(a · c) for the amount a and c coins: for each amount, every coin is tried once.
