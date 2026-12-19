Most questions are about some rows only. A condition after `WHERE` chooses them:

```sql
SELECT name FROM author WHERE country = 'Japan';
```

The database looks at each row and keeps it if the condition is true. A single `=` compares two values. There are also `<>` (not
equal), `<`, `<=`, `>` and `>=`. Texts have **single** quotes.

### Your task

Somebody needs a thick book for a long journey. Return the title and the pages of all books with more than 500 pages.
