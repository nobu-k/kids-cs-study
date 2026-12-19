Large numbers have a small number of different **digits**: only ten. **Radix sort** sorts the
numbers by their last digit, then by the digit before it, and so on up to the first one.

```text
              by the ones     by the tens     by the hundreds
  170             170             802               2
   45             802               2              24
   75               2              24              45
   90              ..              ..              ..
```

It is surprising that this works. Shouldn't sorting by the tens destroy the order of the ones? It
does not, if the method is **stable**: numbers with the same digit must stay in the order in which
they were. Then 24 comes before 29 at the end, because it did so after the first round, and the
second round does not swap two numbers with the same tens digit.

### Algorithm

Use ten buckets, one for each digit. Go through the numbers from first to last and put each one at
the end of its bucket. Then empty the buckets in order, from 0 to 9. Numbers in the same bucket come
out in the order in which they went in, so this is stable.

### Your task

`radix_sort` is provided. It calls `sort_by_digit` for each digit, and this is the function to
write. `power` says which digit to use: 1 for the ones, 10 for the tens, 100 for the hundreds. You
get the digit if you divide the number by `power`, round down, and take the remainder of a division
by 10.

### Cost

Each round takes O(n). The number of rounds is the number of digits of the largest number, for
example 10 rounds for 3,000,000,000. This is how machines sorted punched cards more than 100 years
ago, long before there were computers.
