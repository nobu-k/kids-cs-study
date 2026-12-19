All parts are there. The provided function `apply` does **one** step, by calling your functions:

```text
"SELECT name FROM book JOIN author ON author_id = id WHERE year > 1900"
   |  tokens, split_clauses, plan
FROM   book                        4 rows
JOIN   author ON author_id = id    4 rows with 5 columns
WHERE  year > 1900                 2 rows
SELECT name                        2 rows with 1 column
```

### Your task

Write `run`. It begins with an empty table, sends it through all steps of the plan, and returns the last table.

### You have written a database

It reads SQL, joins, filters, sorts, groups, and does the steps in the right order. What is missing? `INSERT`, indexes, files, and transactions: the other topics of this
part. Can you add `HAVING`, or `LEFT JOIN`?
