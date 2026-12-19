The table `page_view` has 5000 rows. Who wants the rows of the user 77 makes the database read all of them. An **index** is a sorted
list of the values with the places of their rows, like the one at the end of a book:

```sql
CREATE INDEX book_year ON book (year);
```

You never have to mention it in a query. The database decides alone whether it helps. `EXPLAIN QUERY PLAN` shows the decision:

```text
SCAN page_view                                             read all rows
SEARCH page_view USING INDEX view_user (user=?)            go directly to the rows
```

### Your task

Create an index with the name `view_user` for the column `user`.

### What it costs

The index needs room, and it must be changed with each new row. So do not create one for every column. Inside, it is a **B-tree**. You write one in the
topic B-tree.
