A value that is unknown or does not exist is **NULL**. In the table `loan`, `returned` is NULL as long as somebody still has the book.

NULL is strange. Is one unknown value equal to another one? Nobody knows! So each comparison with NULL has the result NULL, and `WHERE`
keeps only the rows whose condition is *true*:

```text
NULL = NULL        NULL        not true
NULL <> 5          NULL        not true
NULL IS NULL       true
5 IS NOT NULL      true
```

### Your task

Return `book_id` and `member_id` of all loans whose book was not returned yet.
