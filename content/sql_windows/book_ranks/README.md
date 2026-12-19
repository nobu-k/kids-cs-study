`RANK()` gives each row its place. The order stands in the window, after `OVER`:

```sql
SELECT name, born, RANK() OVER (ORDER BY born) FROM author;
```

```text
Jane Austen    1775   1
Mary Shelley   1797   2
Jules Verne    1828   3
Leo Tolstoy    1828   3      the same place, as in sports
H. G. Wells    1866   5      so there is no place 4
```

`DENSE_RANK()` would continue with 4, and `ROW_NUMBER()` gives each row another number, even if they are equal.

### Your task

Return the title, the pages and the rank of each book. The longest book has the rank 1.
