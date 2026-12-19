`GROUP BY` makes one row out of many. Sometimes you want to keep the rows, and still know something about all of them. That is what **window
functions** are for:

```sql
SELECT name, born, MIN(born) OVER () FROM author;
```

```text
Jane Austen   1775   1775
Jules Verne   1828   1775      each row sees the smallest year of all rows
...
```

`OVER` opens a window through which a row sees others. With empty brackets, it sees all of them.

### Your task

Return each day with its number of visitors as percent of all visitors, rounded with `ROUND`. (`100.0` avoids the division of whole numbers.)
