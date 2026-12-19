The boss does not want to see a million orders, but how much each customer has spent:

```text
SELECT customer, SUM(price) FROM orders GROUP BY customer

2   30                    1   17
1   12                    2   37
2   7          ->         3   99
3   99
1   5
```

The rows are divided into **groups**, and each group becomes a single row. The table is read only once, whatever the number of
groups is.

### Your task

Write `totals`. It returns the sum of the prices for each customer.
