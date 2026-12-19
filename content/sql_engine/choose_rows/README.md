Now the real work begins. A table has a list of column names and a list of rows. `WHERE year > 1900` looks at one column of each row:

```text
title       author_id   year
Emma        1           1815      1815 > 1900 ?   no
Kokoro      3           1914      1914 > 1900 ?   yes
```

Each function in this topic takes a table and returns a **new table**. So they can be put together in any way, like pipes. That is the idea
behind all relational databases.

### Your task

Write `choose_rows`. It returns a table with the same columns, and only the rows that fulfil the condition. The operator is `=`, `<` or `>`.
