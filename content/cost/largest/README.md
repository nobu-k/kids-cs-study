Two programs can do the same, but one needs a second and the other one a year. In this topic, you learn to
tell which is which **before** you have waited for a year.

Do not count seconds, because they depend on the computer. Count **steps**, and ask how their number grows
with the amount of data, which is usually called **n**.

How many steps does it take to find the largest of n numbers? However clever you are, you have to look at
each of them once:

```text
1,000 numbers      1,000 steps
2,000 numbers      2,000 steps      twice as many
```

With twice as many numbers, it takes twice as long. This cost is written as **O(n)**. Say "O of n".

### Your task

Write `largest`. It returns the largest number of a list, which has at least one number.

Press **Measure** when the tests pass. The time for 5 different lengths should be close to a straight line.

### What is a step?

It does not matter whether a step consists of one operation or of three. 3n steps are O(n), too: with twice as
much data, it still takes twice as long. How *long* a step takes depends on the computer. How the number of
steps *grows* depends on your program.

O(n) is also called *linear*, because of the straight line.
