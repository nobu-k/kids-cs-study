How many percent of all loans have been returned? `COUNT(returned)` leaves out NULL, so it counts the books that are back.

```sql
SELECT COUNT(returned) / COUNT(*) * 100 AS percent FROM loan;
```

The answer should be about 83, but it is 0.

```text
10 / 12 * 100     the division comes first, and whole numbers give a whole number:
0       * 100
```

### Your task

Repair the query. Return the percentage, rounded to whole percent with `ROUND`.

### Not everywhere

PostgreSQL and SQL Server calculate like this, too, but MySQL returns `0.8333`. If you move a program to another database, look at the divisions.
