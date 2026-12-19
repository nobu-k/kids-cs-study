Nobody knows who wrote Beowulf, so its `author_id` is NULL. With `JOIN`, this book disappears from the result, because no author fits. That is
a common mistake: the numbers are too small, and nobody notices.

`LEFT JOIN` keeps **all rows of the left table**. Where no partner exists, the columns of the right table are NULL:

```text
book              author            book LEFT JOIN author
Emma     1        1  Austen         Emma      Austen
Beowulf  NULL                       Beowulf   NULL
```

### Your task

Return the title of **every** book with the name of its author, or NULL.
