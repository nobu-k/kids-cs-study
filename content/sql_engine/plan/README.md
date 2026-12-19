A query begins with `SELECT`. But what should it select from, if no table has been read yet? The steps are done in **another order**:

```text
1. FROM     read the table
2. JOIN     add another one
3. WHERE    choose rows
4. GROUP    make groups
5. ORDER    sort
6. LIMIT    cut off the rest
7. SELECT   choose the columns
```

This explains many strange error messages. `WHERE count > 5` fails, because at this moment, nobody has counted yet. And `LIMIT 3` returns the *first*
three only because the rows have been sorted before.

### Your task

Write `plan`. It returns the keywords of the query in the order in which they must be executed.

### Real planners

change the order when the result stays the same. For example, they choose the rows **before** the join, so that fewer rows have to be joined.
