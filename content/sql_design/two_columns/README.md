This query chooses rows *and* sorts them:

```sql
SELECT day, seconds FROM page_view WHERE user = 77 ORDER BY day;
```

With an index for `user`, the database finds the rows quickly, but then it has to sort them. An index can contain **two columns**. It is sorted by the
first one, and where this is equal, by the second one, like a phone book with family names and first names:

```text
(user, day)
76   2024-06-20
77   2024-01-03   <--- begin here
77   2024-01-09
77   2024-02-14        the days are in order already
78   2024-01-01   <--- stop
```

### Your task

Create the index `view_user_day`, so that the query above needs no sorting. The order of the columns matters!

### Which questions does it answer?

A phone book helps to find all people called Smith, but not all people called Anna. In the same way, this index helps with `user` alone, but not
with `day` alone.
