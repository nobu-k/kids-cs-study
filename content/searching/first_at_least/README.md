Often, "it is not there" is not the answer you need. Where would the number **belong**? Which is the first
train after half past eight? Which prices are at least 10? All of these ask for the first number that is
**not smaller** than the wanted one.

```text
position   0   1   2   3   4   5
         [ 2 | 4 | 4 | 4 | 9 | 12 ]

first_at_least(numbers, 4)   returns 1, the first 4
first_at_least(numbers, 5)   returns 4, because 9 is the first number from 5 on
first_at_least(numbers, 20)  returns 6, the position after the last number
```

### Your task

Write `first_at_least`. It always returns a position, never `None`. Use binary search, but do not stop
when you see the wanted number: there could be equal numbers to its left.

### What it is good for

- All numbers from 4 to 9 are side by side: from `first_at_least(4)` up to `first_at_least(10)`. That is how
  a database finds all rows between two values.
- If you insert a number at this position, the list stays sorted.

### In standard libraries

Rust `partition_point` · C++ `std::lower_bound` · Python `bisect.bisect_left`
