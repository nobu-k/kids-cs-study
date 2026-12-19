The worst mistakes are not those with an error message. They are queries that return **something**, which is wrong. In this topic, each section has such a query. Run it, compare the
result with the expected one, and find out why.

This query looks for members whom nobody has invited. But it returns no one:

```sql
SELECT name FROM member WHERE invited_by = NULL;
```

### Your task

Repair the query.

### Why does the database not warn you?

Because the query is allowed. `NULL` means "unknown", and the answer to "is it equal to something unknown?" is unknown as well. `WHERE` keeps only rows for which the answer is yes.
