`GROUP BY` puts rows with the same value together. Then `COUNT`, `SUM` and the others work on **each group**:

```sql
SELECT country, COUNT(*) FROM author GROUP BY country;
```

```text
England   Jane Austen, Mary Shelley, H. G. Wells   --->   England  3
France    Jules Verne                              --->   France   1
...
```

There is one row per group. So after `SELECT`, only the columns from `GROUP BY` make sense, and functions such as `COUNT`. Which author
should stand next to "England", if there are three?

### Your task

Return each genre with its number of books.

### How it works

You can write it yourself: see `totals` in the topic Database. A hash map has a number for each group.
