"The longest book of **each** genre" is harder than it sounds. `GROUP BY genre` with `MAX(pages)` returns the number, but not the title.

`PARTITION BY` divides the rows into groups, and each row sees only its own group:

```text
ROW_NUMBER() OVER (PARTITION BY genre ORDER BY pages DESC)

novel       War and Peace      1225   1
novel       Anna Karenina       864   2
novel       Emma                474   3
adventure   The Mysterious …    723   1      a new group begins with 1
```

Now keep the rows with the number 1.

### Your task

`WHERE` works before the windows, so it does not know the numbers yet. Therefore the query has two steps. Write the first one: it returns
`genre`, `title`, and the number within the genre, called `place`.
