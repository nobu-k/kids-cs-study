A program asks for a name, and builds a query from it: `"SELECT * FROM user WHERE name = '" + name + "'"`. Now somebody types a strange name:

```text
x' OR '1' = '1

SELECT * FROM user WHERE name = 'x' OR '1' = '1'       all users!
```

The quotation mark in the name ends the text, and the rest becomes part of the **program**. This is called *SQL injection*, and it has cost millions of people their data.

In SQL, two marks in a row stand for one letter `'`. So the name becomes harmless:

```text
'x'' OR ''1'' = ''1'        one long, strange name
```

### Your task

Write `quote`. It returns the text as it has to stand in a query.

### Even better

Do not put data into the query at all. Every database accepts them separately: `execute("… WHERE name = ?", name)`. Then no one can forget the quoting.
