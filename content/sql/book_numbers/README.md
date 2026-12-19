Some functions look at **all rows together** and return one value:

```text
COUNT(*)         the number of rows
COUNT(year)      the number of rows in which year is not NULL
SUM(pages)       the sum
MIN(year)        the smallest value, and MAX the greatest one
AVG(pages)       the average
```

The result of such a query has a single row. NULL is left out, so Beowulf does not disturb `MIN(year)`.

### Your task

Return one row with the number of books, the year of the oldest one, and the average number of pages, rounded with `ROUND`.
