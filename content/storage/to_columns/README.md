"What is the average number of pages?" needs only one column. But rows are stored one after the other, so the database also reads all titles,
genres and years in between.

```text
by rows       Emma 1815 474 | Kokoro 1914 248 | Beowulf 1000 120
by columns    Emma Kokoro Beowulf | 1815 1914 1000 | 474 248 120
                                                     read only this
```

A **column store** keeps the values of each column together. It is a hundred times faster for statistics about millions of rows. But to insert
one row, it has to write to many places.

### Your task

Write `to_columns`. It gets the rows, which all have the same length, and returns the columns. A table without rows has no columns here.

### Two kinds of databases

A shop uses rows: it adds an order, and looks at one order. The report at the end of the year uses columns: it adds up one column of all orders.
