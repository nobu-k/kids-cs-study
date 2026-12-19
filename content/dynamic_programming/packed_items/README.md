Like with the coins, the table only contains numbers, but the items can be found by going through it
backwards.

### Algorithm

Begin at the last entry: all items, full capacity. Compare it with the entry **above** it, the best
value without the last item.

- Are they equal? Then the last item was not needed.
- Are they different? Then it was packed. Its weight is no longer available for the other items, so
  go on with a smaller capacity.

```text
capacity          0   1   2   3   4   5
no items          0   0   0   0   0   0
+ lamp            0  [2]  2   2   2   2        2 is not 0: lamp packed
+ radio           0  [2]  2   5   7   7        2 equals 2: no radio
+ clock           0   2   2   5   7  [8]       8 is not 7: clock packed, capacity 5 - 4 = 1
```

### Your task

Write `packed_items`. It gets the table from `best_values` and returns the numbers of the packed
items in ascending order. The first item has the number 0.
