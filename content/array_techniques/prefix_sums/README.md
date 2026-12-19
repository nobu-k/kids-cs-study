A hiking app knows how many meters you went up on each day of a long tour. How many meters were it
after 1 day, after 2 days, after 3 days, and so on?

```text
numbers:              3     1     4     1     5

prefix_sums:    0     3     4     8     9     14
                ↑     ↑     ↑
                |     |     the first two: 3 + 1
                |     the first one: 3
                nothing yet
```

The list of these sums is called the **prefix sums**. The sum at position `i` is the sum of the first `i`
numbers. So the list begins with 0, the sum of no numbers at all, and it has **one element more** than
the list of numbers.

### Your task

Write `prefix_sums`. It returns the list of all these sums. Do not add up the same numbers again for each
of them.

You will see in the next section what this list is good for.

### Cost

O(n) with one addition per number. Adding up each beginning from the start would be O(n²).

### In standard libraries

Python `itertools.accumulate` · C++ `std::partial_sum` · Rust `Iterator::scan`
