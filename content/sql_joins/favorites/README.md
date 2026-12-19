Queries inside of queries become hard to read. `WITH` gives them a name **before** they are used. Then you can read them like a program, from top
to bottom:

```sql
WITH old AS (
    SELECT title, year FROM book WHERE year < 1850
)
SELECT COUNT(*) FROM old;
```

`old` works like a table, but it exists only during this query. You can use it several times.

### Your task

Which books are the most popular ones? Return the title and the number of loans of each book that has the **highest** number. There can be more
than one, so `LIMIT 1` would be wrong.

The first step is written already.
