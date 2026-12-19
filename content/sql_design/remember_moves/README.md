The library wants to remember when members move to another town. Each program that changes `member` would have to think of it. Or the database does it
alone, with a **trigger**:

```sql
CREATE TRIGGER no_empty_book AFTER DELETE ON book
BEGIN
    INSERT INTO deleted VALUES (old.title);
END;
```

It runs the statements between `BEGIN` and `END` for each row that changes. `old` is the row before the change, `new` the row after it.

### Your task

The trigger is created already. Write the statement inside: insert a row into `moved` with the number of the member, the old town and the new
one.

### Be careful

Triggers are invisible. Somebody who reads the program does not see why a second table changes. Use them rarely, and for simple things.
