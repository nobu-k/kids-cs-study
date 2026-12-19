A loan of the book 99 makes no sense if there is no book 99. A **foreign key** prevents it:

```sql
author_id INTEGER REFERENCES author (id)
```

Now the database refuses

- a row that refers to an author who does not exist, and
- deleting an author to whom a book still refers.

A program can forget such a check, and ten programs that use the same database forget it for sure. The database never does.

### Your task

Create the table `reservation` for members who wait for a book. Its columns are `id` (the primary key), `book_id` and `member_id`. The last two
must not be missing, and must refer to `book` and `member`.
