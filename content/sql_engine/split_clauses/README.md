Each part of a query begins with a **keyword**. Collect what comes after it:

```text
SELECT title , year FROM book ORDER BY year DESC

SELECT    title  year
FROM      book
ORDER     year  DESC
```

The commas and the word `BY` are only there for people. Leave them out.

### Your task

Write `split_clauses`. It returns a map from each keyword to the tokens that follow it.

### And if the query is wrong?

A real database checks the grammar, and says what it had expected. How to do this with any grammar is the subject of the topics Calculator and Your own
language.
