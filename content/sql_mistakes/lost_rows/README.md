How many books has each member borrowed since March? Everybody should be in the list, even with the number 0. That is why there is a `LEFT JOIN`:

```sql
SELECT name, COUNT(loan.id)
FROM member LEFT JOIN loan ON loan.member_id = member.id
WHERE lent >= '2024-03-01'
GROUP BY member.id;
```

Still, some members are missing.

### Your task

Repair the query, so that all members are in the result.

### How to remember it

`ON` decides which rows are **partners**. `WHERE` decides which rows **stay** after the join, and throws out the ones with NULL that the `LEFT JOIN` has saved.
