There is an index for `day`. Still, this query reads all 5000 rows:

```sql
SELECT COUNT(*) FROM page_view WHERE substr(day, 1, 7) = '2024-03';
```

The index is sorted by `day`, but the query asks for the result of a **function**. The database does not know that both have the same order. It is
like looking for all words that end with "ing" in a dictionary.

Leave the column alone on its side of the comparison, and the index works again.

### Your task

Write the condition for March 2024 in another way: as a range of days. The result must be the same, with far fewer steps.

### A rule

`WHERE column = calculation` is fast, `WHERE calculation(column) = value` is slow. So write `price > 100 / 1.2` instead of `price * 1.2 > 100`.
