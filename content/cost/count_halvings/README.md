Think of a number between 1 and 1000. If I may ask "is it larger than 500?", then "is it larger than
250?", and so on, I need only about 10 questions. Each answer rules out **half** of the numbers that
are left.

So what counts is how many times you can halve a number until only 1 is left:

```text
 9 times:   1000  →  500  →  250  →  125  →  62  →  31  →  15  →  7  →  3  →  1
10 times:   2000  →  1000  →  500  →  250  →  ...  →  3  →  1
```

With twice as many numbers, it is only **one more step**. This cost is written as **O(log n)**, and it is nearly
as good as O(1).

### Your task

Write `count_halvings`. It returns how many times n can be halved until it is 1. Round down, as in
the example.

### How good it is

The result is surprisingly small, also for huge numbers:

| n | halvings |
|---|---|
| 1,000 | 9 |
| 1,000,000 | 19 |
| 1,000,000,000 | 29 |

This number is called the **logarithm** of n, or log n for short, and the cost is also called *logarithmic*.

It is the reason why you find a word in a dictionary so quickly, even though you do not read all of
it. Wherever the data is sorted, or is a tree, you will meet the logarithm again.
