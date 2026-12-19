With the memo, the question for 5 steps has to wait for those for 4 and 3, and these wait for smaller ones.
The **first answers** that get finished are always the smallest ones.

So you can also go the other way round, without recursion: begin with the smallest staircase and work your
way up. Write the answers into a **table**. When you get to a number, the two answers that it needs are
there already.

```text
steps   0   1   2   3   4   5
ways    1   1   2   3   5   8
                    ^   ^   ^
                    3 + 5 = 8
```

To solve each small problem only once and to use its answer again is called **dynamic programming**,
with a memo or with a table.

### Your task

Write `climb_stairs` with a loop. Let the table grow from the answers for 0 and 1 steps up to the
one for `steps`.

Press **Measure** when your code passes the tests, and compare all three functions.

### Memo or table?

| | Recursion with a memo | Loop with a table |
|---|---|---|
| Direction | from the top down | from the bottom up |
| Order of the answers | comes by itself | you have to find it |
| Calculates | only what is needed | every entry |
| Large inputs | many calls wait for each other | no problem |

Many people find the rule first and write it as recursion with a memo. If it has to be faster, they turn it
into a loop.

### Cost

Both take O(n). But the loop can do with less memory: it never needs more than the last two answers. Can
you write it without a list?
