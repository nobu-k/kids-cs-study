There is an old legend about the inventor of chess. The king was so happy about the game that the
inventor could ask for any reward. They asked for grains of wheat: one for the first field of the
board, two for the second, four for the third, and for each field twice as many as for the one before.

```text
field     1    2    3    4     5     6   ...   64
grains    1    2    4    8    16    32   ...    ?
```

This time, the code is written already. It says exactly what the legend says: a field has as many
grains as the one before, and the same number again. **The code is correct.**

### First, watch it

Press **Run**. The first tests pass at once. The last one wants to know the number for some later
fields, and finally for field 64, the last one of the board.

Wait as long as you like. Then press **Stop**. (Rust programs are stopped after 10 seconds anyway.)

### What has happened?

Each call makes two calls, and each of these makes two calls again:

```text
grains(4)                            1 call
grains(3)  grains(3)                 2 calls
grains(2)  grains(2)  ...            4 calls
grains(1)  grains(1)  ...            8 calls
```

Every field **doubles the work**. This cost is called **O(2ⁿ)**, or *exponential*:

| field | calls | time, with a billion calls per second |
|---|---|---|
| 10 | 1,023 | nothing that you would notice |
| 30 | 1,073,741,823 | 1 second |
| 40 | 1,099,511,627,775 | 18 minutes |
| 64 | 18,446,744,073,709,551,615 | 585 years |

The program is not wrong, and it is not in an endless loop. It would finish one day. But nobody will be
there to see it. Python is slower than a billion calls per second, so there it takes even longer.

### Your task

Change `grains`, so that it answers for field 64 at once. One small change is enough. Does the function
really have to ask the same question **twice**?

### Cost

With a single call for each field, it is O(n): 64 calls instead of 18 quintillion. No computer in the
world could have made up for this difference. Only the algorithm can.
