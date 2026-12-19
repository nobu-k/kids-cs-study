An index is fast, isn't it? Not always. The rows that it finds lie **anywhere** in the table, so each of them can mean another page:

```text
a table with 1,000,000 rows on 10,000 pages

id = 4711                 1 row            index: 1 page       good
town = 'Oslo'            500 rows          index: 500 pages    good
year > 1900          800,000 rows          index: 800,000 pages!
                                           the whole table has only 10,000
```

So before each query, the **planner** of the database calculates what each way costs, and takes the cheaper one.

### Your task

Write `scan_or_index`. It returns `"index"` or `"scan"`. `matches` is the estimated number of matching rows, and `pages` the size of the table. If both
cost the same, choose the scan.

### Why is my query suddenly slow?

When the table grows, the estimates change, and one day the planner chooses another way. If its numbers are old, the new way can be a bad one.
