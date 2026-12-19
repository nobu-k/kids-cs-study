You may take home as much as you can carry. Each item has a weight and a value, and there is only
one of each. Which items give you the greatest value without being too heavy?

```text
               weight   value
item 0  lamp      1        2
item 1  radio     3        5          you can carry 5
item 2  clock     4        6
```

Trying all combinations is possible for three items. But each item doubles their number, and for 50
items there are more than a quadrillion. This is the **knapsack problem**.

### Algorithm

Look at the items one after the other. For each one there are two possibilities:

- **Leave it.** Then you get the best value of the earlier items, with the same capacity.
- **Take it.** Then you get its value, plus the best value of the earlier items with the capacity
  that is left.

The better one wins. In both cases, you need answers for fewer items and for other capacities. So
the table needs two directions. The entry in row i and column c is the best value with the *first i
items* and the capacity c:

```text
capacity          0   1   2   3   4   5
no items          0   0   0   0   0   0
+ lamp            0   2   2   2   2   2
+ radio           0   2   2   5   7   7
+ clock           0   2   2   5   7   8        8 = clock (6) + best with capacity 1 (2)
```

### Your task

Write `best_values`. It returns this table as a list of rows. Each item is a tuple `(weight,
value)`. There is one more row than there are items, and one more column than the capacity.
