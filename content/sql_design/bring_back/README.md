`UPDATE` changes values in rows that exist already:

```sql
UPDATE member SET town = 'Rome' WHERE id = 7;
```

The condition is important. **Without `WHERE`, all rows change**, and nobody asks whether you are sure. A good habit is to write a `SELECT`
with the same condition first.

### Your task

Fay (member 6) brings Emma (book 1) back on `'2024-04-20'`. Store this date in the loan that is still open. Fay may have borrowed the same book
before, and these old loans must not change.
