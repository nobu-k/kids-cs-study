The database keeps some pages in memory. When there is no room, one has to go. The LRU cache drops the page that has not been used for the longest
time. But many queries read a whole table, again and again:

```text
room for 3 pages, the table has 4:   1 2 3 4 1 2 3 4

drop the oldest   1 2 3   drop 1, load 4   drop 2, load 1   drop 3, load 2 ...
                  always the one that is needed next!
drop the newest   1 2 3   drop 3, load 4   1 is there   2 is there   ...
```

The operating system does not know what comes next. The **database does**, because it knows the query. So it manages its memory itself.

### Your task

Write `count_loads`. It returns how many pages must be loaded if the page that was loaded **last** is always dropped.
