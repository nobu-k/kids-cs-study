The query in the brackets returns everybody who has invited somebody. All others should be the answer:

```sql
SELECT name FROM member
WHERE id NOT IN (SELECT invited_by FROM member);
```

The result is empty! The list in the brackets is `NULL, 1, 1, 2, 4, 4, NULL`. Is 7 **not** in it?

```text
7 is not 1, not 2, not 4 ...     and is it equal to the unknown value?     unknown!
```

So the database cannot say "no, it is not in the list" for sure.

### Your task

Repair the query.

### A safe habit

`NOT EXISTS (SELECT * FROM member AS guest WHERE guest.invited_by = member.id)` never has this problem. Many people use it instead of `NOT IN`, always.
