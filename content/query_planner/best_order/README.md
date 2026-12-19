`A JOIN B JOIN C` can be calculated in any order. The result is the same, but not the work. What counts is how many rows there are **in between**:

```text
a million orders, 1000 products, 1 customer in Oslo (with 10 orders)

(orders, products), customer     1,000,000 rows in between
(orders, customer), products            10 rows in between
```

The provided function `order_cost` adds up these rows. `shrink[a][b]` says by how much the pairs of two tables shrink. 1 means that the tables have
nothing to do with each other.

### Your task

Write `best_order`. It returns the order of the tables with the lowest cost. If several are equal, return the first one.

### What if there are 12 tables?

12 tables have 479 million orders. So real planners use dynamic programming, and for even more tables, they only guess.
