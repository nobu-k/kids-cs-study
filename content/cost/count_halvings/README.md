Think of a number between 1 and 1000. If I may ask "is it larger than 500?", then "is it larger than
250?", and so on, I need only 10 questions. Each answer rules out **half** of the numbers that are
left.

How many times can you halve a number until only 1 is left?

```text
1000  →  500  →  250  →  125  →  62  →  31  →  15  →  7  →  3  →  1        9 times
```

### Your task

Write `count_halvings`. It returns how many times n can be halved until it is 1. Round down, as in
the example.

### Cost

The result is surprisingly small, also for huge numbers:

| n | halvings |
|---|---|
| 1,000 | 9 |
| 1,000,000 | 19 |
| 1,000,000,000 | 29 |

This number is called the **logarithm** of n, or log n for short. A program that halves its work with
every step takes **O(log n)**, which is called *logarithmic*. With **twice** as much data, there is
only **one more step**. That is nearly as good as O(1).

It is the reason why you find a word in a dictionary so quickly, even though you do not read all of
it. Wherever the data is sorted, or is a tree, you will meet the logarithm again.
