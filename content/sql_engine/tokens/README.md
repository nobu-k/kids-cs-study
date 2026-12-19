Where does SQL come from? Somebody has to write the program that understands it. In this topic, that is **you**: at the end, your database answers queries
with joins, conditions and groups.

A query is only a text at first. So cut it into pieces, the **tokens**:

```text
SELECT title FROM book WHERE genre = 'science fiction'

SELECT   title   FROM   book   WHERE   genre   =   'science fiction'
\____/                                         |   \_______________/
 word                                         sign   text, with its quotation marks
```

### Your task

Write the middle of `tokens`: how **long** is the next piece? The rest of the query never begins with a space.

### The plan

1. Cut the query into tokens, and these into clauses.
2. Write a function for each clause: `WHERE`, `SELECT`, `ORDER BY`, `GROUP BY`, `JOIN`.
3. Run them in the right order.
