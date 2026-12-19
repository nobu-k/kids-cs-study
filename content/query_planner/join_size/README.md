How many rows does a join return? If all pairs were allowed, it would be `left · right`. But the keys must be equal. Suppose that a column has
**100 different values**. Then a pair is equal by chance in one of 100 cases:

```text
1000 orders, 100 customers      orders.customer = customers.id
100 different values
1000 · 100 / 100 = 1000         each order finds its customer
```

If the two columns do not have the same number of different values, the **larger** number counts.

### Your task

Write `join_size` with a whole division.

### How wrong can it be?

Very. If one customer has made half of all orders, the guess fails. And with each further join, the errors are multiplied. This is the most common
reason for slow queries.
