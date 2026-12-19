A **database** stores tables. This is a table with orders. Each row says who has bought something, and for how much:

```text
customer   price
2          30
1          12
2          7
```

People ask databases in the language SQL. They only say **what** they want to know, for example:

```text
SELECT * FROM orders WHERE customer = 2
```

**How** to find it is the job of the database. In this chapter, you write the inside of one.

### Your task

Begin with the simplest way: write `orders_of`. It looks at every row and returns those of one customer, in the order of the
table.
