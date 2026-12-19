Each name is stored only **once**, in the table of the customers. An order contains just the id. So if somebody changes their name,
there is only one row to change. To see both together, you **join** the tables:

```text
SELECT name, price FROM orders JOIN customers ON orders.customer = customers.id

orders          customers           result
2   30          1   Ana             Ben   30
1   12          2   Ben             Ana   12
2   7                               Ben   7
```

### Your task

Write `join`. It returns a pair of name and price for each order, in the order of the orders. If the customer is not in the table, the
order is left out.

The last test uses large tables.
