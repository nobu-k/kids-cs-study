The table `book` does not contain the name of the author, only a number, `author_id`. The name is in the table `author`, and it is there
**once**, even if somebody has written a hundred books.

`JOIN` puts the rows of both tables together. `ON` says which of them fit:

```sql
SELECT name, lent
FROM loan JOIN member ON member.id = loan.member_id;
```

Both tables have a column `id`. So write the table in front of it: `member.id`.

### Your task

Return the title of each book with the name of its author.

### How it works

In the topic Database, you write `join` yourself. Some books may be missing in this result. Which ones? See a later section.
