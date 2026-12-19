Two siblings inherit a collection of coins, and each coin has a value. Can they split it so that both get
**exactly the same**?

```text
values 2, 3, 7, 8        total 20, so each should get 10        2 + 8 = 3 + 7    yes
values 2, 2, 5, 5, 8     total 22, so each should get 11                         no
```

The program below tries all choices: each coin either goes to the first sibling, or it does not. If you did
the topic Recursion, you know this from `subsets`.

### First, watch it

Press **Run**. The last collection has only 60 coins. Press **Stop** when you have seen enough.

### What has happened?

Each coin **doubles** the number of choices: O(2ⁿ).

```text
10 coins                      1,024 choices
20 coins                  1,048,576
60 coins  1,152,921,504,606,846,976
```

A collection with 60 coins is not large. It would fit into your pocket. But nobody can try out a quintillion
choices.

### The idea that saves it

Very many of these choices have **the same sum**. And to go on, only the sum matters, not how you got there.
So do not ask "which choices are there?", but "**which sums can be reached?**"

```text
at first:        0
after the 2:     0  2
after the 3:     0  2  3  5
after the 7:     0  2  3  5  7  9  10  12
after the 8:     0  2  3  5  7  8  9  10  11  12  13  15  17  18  20
                                      ↑
                                      10 can be reached
```

### Your task

Write `can_split` with a set of the sums that can be reached. If the total is odd, the answer is "no" already,
and that part is provided.

### Cost

There cannot be more sums than the total value. So it takes O(n · total): for the 60 coins, less than a hundred
thousand steps. This is **dynamic programming**, and there is a topic about it.
