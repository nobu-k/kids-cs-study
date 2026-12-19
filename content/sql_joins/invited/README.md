Some members were invited by others. The number of this other member is in `invited_by`. So the partner is in the **same table**.

You can join a table with itself. But then the two copies need different names, which `AS` gives them:

```sql
SELECT a.title, b.title
FROM book AS a JOIN book AS b ON b.author_id = a.author_id
WHERE a.id < b.id;             -- pairs of books by the same author
```

### Your task

Return two columns: the name of each member who was invited, and the name of the member who invited them.

### Where it is used

Employees and their boss, folders inside of folders, answers to messages: always when a row refers to another one of its kind.
