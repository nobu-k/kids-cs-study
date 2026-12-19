The rows of a table have no order. If you need one, ask for it at the end of the query:

```sql
SELECT name, born FROM author ORDER BY born;              -- the oldest one first
SELECT name, born FROM author ORDER BY born DESC, name;   -- the youngest one first; if two are equal, by name
```

`LIMIT` keeps only the first rows of the sorted result.

### Your task

Return the title and the pages of the **three longest** books, the longest one first.

### Where it is used

Nearly every page with a list does this: the newest messages, the cheapest flights, the best results of a search.
