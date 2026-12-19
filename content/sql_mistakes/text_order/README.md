Who has won? The list should begin with the most points:

```sql
SELECT player, points FROM game ORDER BY points DESC;
```

But Ana is first with 95, and Cem is last with 1005. Somebody has chosen the type `TEXT` for the points, so they are sorted like **words**:

```text
95 ... 9 ... 88 ... 120 ... 1005          9 comes after 1, as b comes after a
```

### Your task

Repair the query, without changing the table.

### The real cure

is another type for the column. Here, you only treat the symptom, in this query. The next person who writes one makes the same mistake again.
