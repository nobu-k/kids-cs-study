A **database** keeps its data in tables. The one in this chapter belongs to a small library. It has the tables `author`, `book`,
`member` and `loan`, and a real database engine runs in your browser: **SQLite**, which is also in every phone.

You ask questions in a language of its own, **SQL**. You say *what* you want, and not how to find it:

```sql
SELECT name, born FROM author;
```

This returns two columns of the table `author`, with all its rows.

### Your task

Return the title and the year of all books. Unfold the code above yours to see the tables.

### SQL is everywhere

SQL is from 1974, and it is still the language of nearly all databases: PostgreSQL, MySQL, Oracle, SQL Server and SQLite. The
small differences between them do not matter in this chapter.
