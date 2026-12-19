`WHERE` looks at single rows, **before** there are groups. It cannot know how large a group will be. For this, there is `HAVING`, which chooses
groups:

```sql
SELECT country, COUNT(*) FROM author
WHERE born > 1780          -- first: choose rows
GROUP BY country           -- second: make groups
HAVING COUNT(*) >= 2;      -- third: choose groups
```

### Your task

Who reads a lot? Return `member_id` and the number of loans for all members with **at least 3** loans.

### The order of the parts

You always write `SELECT`, `FROM`, `WHERE`, `GROUP BY`, `HAVING`, `ORDER BY`, `LIMIT`. The database begins with `FROM`, and `SELECT` comes only after
`HAVING`.
