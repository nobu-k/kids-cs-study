`JOIN` puts tables *side by side*. `UNION` puts results **one below the other**. Both need the same number of columns:

```sql
SELECT town FROM member
UNION
SELECT country FROM author;
```

`UNION` removes repetitions, like `DISTINCT`. `UNION ALL` keeps all rows, and it is faster, because nothing has to be compared.

### Your task

Make one list of all people: the name of each author with the text `'author'` in a second column, and the name of each member with
`'member'`. Nobody may be lost, even if two members have the same name.

Sort the list by name. `ORDER BY` stands once, at the very end.
