With a million orders, looking at every row takes far too long. The last pages of a book have a solution: an **index**, which
says on which pages a word appears.

```text
position   customer   price            index
0          2          30               1 -> [1, 4]
1          1          12               2 -> [0, 2]
2          2          7                3 -> [3]
3          3          99
4          1          5
```

The orders of customer 2 are at the positions 0 and 2. No other row has to be read.

### Your task

Write `build_index`. It returns a dictionary with the positions of the orders of each customer. The function `fast_orders_of`
uses it.
