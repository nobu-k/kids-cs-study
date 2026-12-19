`SELECT year, title` returns two columns, and in this order:

```text
title    author_id   year            year   title
Emma     1           1815     -->    1815   Emma
Kokoro   3           1914            1914   Kokoro
```

This step is called a **projection**. Although `SELECT` is the first word of the query, it happens at the very end: `WHERE` may need a column that nobody wants
to see.

### Your task

Write `project`. It returns a table with the columns `names`.
