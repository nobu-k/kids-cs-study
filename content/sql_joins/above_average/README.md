Which books are longer than the average? You could ask for the average first, and write the number into a second query. But tomorrow, with a
new book, this number is wrong.

A query in **brackets** can stand where a value belongs:

```sql
SELECT name FROM author
WHERE born = (SELECT MIN(born) FROM author);
```

The database runs the inner query once, and uses its result for each row.

### Your task

Return the title and the pages of all books that are longer than the average, the longest one first.
