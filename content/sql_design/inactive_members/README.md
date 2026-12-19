`DELETE` removes whole rows. As with `UPDATE`, everything depends on the condition:

```sql
DELETE FROM loan WHERE returned < '2024-02-01';
```

### Your task

The library deletes the data of members who have **never borrowed** a book. A query in brackets can say who has.

### Delete or mark?

Many programs do not really delete: a column `deleted_at` says that a row does not count anymore. So a mistake can be undone. But personal
data that is no longer necessary has to go for real; in many countries, the law says so.
