`CASE` chooses one of several values. It checks the conditions from top to bottom, and the first one that is true wins:

```sql
SELECT name,
       CASE
           WHEN born < 1800 THEN 'very old'
           WHEN born < 1850 THEN 'old'
           ELSE 'not so old'
       END AS age
FROM author;
```

### Your task

Return the title of each book and its `length`: `'short'` for less than 200 pages, `'medium'` for less than 600, and `'long'` for all others.
