For each author, this query should return the number of books, and how many times they were lent:

```sql
SELECT name, COUNT(book.id), COUNT(loan.id)
FROM author
JOIN book ON book.author_id = author.id
LEFT JOIN loan ON loan.book_id = book.id
GROUP BY author.id;
```

But the number of books is too large for some. The reason: a book with three loans is in the joined table **three times**.

```text
name      title          loan
Shelley   Frankenstein   1
Shelley   Frankenstein   7       the same book again
Shelley   Frankenstein   12      and again
```

### Your task

Repair the query.

### It gets worse

With `SUM(pages)`, `DISTINCT` does not help, because two different books can have the same number of pages. Then add up in a query of its own first, and join its result.
