A table has a name and columns. Each column has a type, such as `INTEGER`, `REAL` or `TEXT`, and maybe some rules:

```sql
CREATE TABLE pet (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    born INTEGER
);
```

- `PRIMARY KEY`: this column identifies a row. Two rows can never have the same value.
- `NOT NULL`: the value must not be missing. A pet needs a name, but maybe nobody knows when it was born.

### Your task

The library rents out rooms. Create the table `room` with a number (`id`), a `name` that must not be missing, and the number of `seats`, which
may be unknown.
