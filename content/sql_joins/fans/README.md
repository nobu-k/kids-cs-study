`IN` checks whether a value is in a list. The list can be the result of a query:

```sql
SELECT name FROM author WHERE country IN ('France', 'Japan');
SELECT title FROM book WHERE author_id IN (SELECT id FROM author WHERE country = 'England');
```

In the second line, each book appears **once**. A `JOIN` would repeat rows when there are several partners.

### Your task

Return the names of all members who have borrowed at least one book of the genre `'science fiction'`, each name once.

### NOT IN and NULL

`x NOT IN (1, 2, NULL)` is never true: x could be the unknown value. So be careful when the inner query can return NULL.
