With the memo, you began with all items. Now go from the bottom up, with **loops**: begin without items, add
them **one after the other**, and write a row for each of them. So the best values without an item are
always there when `best_with_item` needs them.

```text
capacity          0   1   2   3   4   5
no items          0   0   0   0   0   0
+ lamp            0   2   2   2   2   2
+ radio           0   2   2   5   7   7
+ clock           0   2   2   5   7   8
```

The entry in row i and column c is the best value with the *first i items* and the capacity c. Each row
needs only the row above it. The last entry is the answer for all items.

This table has **two directions**, the items and the capacity. The table for the coins had only one.

### Your task

Write `best_values`. It returns this table as a list of rows. Each item is a tuple `(weight, value)`. There is
one more row than there are items, and one more column than the capacity.

### Cost

O(n · c) for n items and the capacity c, instead of O(2ⁿ) for trying all combinations.
