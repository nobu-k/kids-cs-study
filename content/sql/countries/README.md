Where do the authors come from? If you ask for the column `country`, England is there three times. `DISTINCT` removes the repetitions:

```sql
SELECT DISTINCT born FROM author;
```

It looks at the *whole row* of the result. With two columns, rows disappear only if both are equal.

### Your task

Return the countries of all authors, each of them once, in alphabetical order.
