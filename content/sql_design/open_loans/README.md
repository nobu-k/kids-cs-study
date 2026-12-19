The people at the desk ask the same question every day: which books are lent at the moment, and who has them? A **view** gives this query a
name:

```sql
CREATE VIEW old_book AS
SELECT title, year FROM book WHERE year < 1850;

SELECT * FROM old_book;
```

It looks like a table, but nothing is copied. Each time, the database runs the query with the current data.

### Your task

Create the view `open_loan` with the columns `title` (of the book) and `name` (of the member) for all loans that are not returned yet.

### Where it is used

A view also protects data: somebody may read the view, but not the tables behind it.
