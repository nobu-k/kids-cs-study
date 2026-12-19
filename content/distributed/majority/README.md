Large websites store everything on several computers. If one fails, the others go on. But now they have to **agree**. Suppose five
computers vote about a new value, and the network breaks into two parts:

```text
part 1:  A  B          2 votes for "red"
part 2:  C  D  E       3 votes for "blue"
```

No part sees the other one. If each simply decided on its own, there would be two truths. So a decision needs **more than half of all**
computers, not only of those that you can reach. There can never be two such majorities at the same time.

### Your task

Write `majority`. It returns the value with more than half of all votes, or `None`.
