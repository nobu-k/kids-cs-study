### The problem

A café is looking for help on the next days, and pays a different amount for each day. You may choose
your days, with one rule: never work on two days in a row.

```text
day:         1    2    3    4    5
payment:    20   50   40   10   60

a plan:           50             60     =  110
a better one: 20       40        60     =  120
```

The second plan is better, even though it does without the 50.

### Your task

Write `best_shifts`. It gets the payments and returns the largest sum that you can earn.

There is a test with many days. If your function tries all possible plans, it will take too long.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

**Dynamic programming**. Trying all plans takes exponential time, since each day can double their
number. But all these plans share the same question: what is the best sum up to a certain day? There
are only n such questions, and each one is easy if you know the answers to the two before it.

Plans that sound clever are wrong: taking every second day fails for 60 10 20 70, and taking the best
day first fails for 50 60 50. If a problem is about the *best* choice and one decision limits the next
ones, try dynamic programming.

</details>
