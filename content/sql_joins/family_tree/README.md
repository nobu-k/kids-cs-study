Ana has invited Ben and Cem. Ben has invited Dora, and Dora has invited others. Who is here because of Ana? Each `JOIN` goes one step further, but how
many steps are there?

`WITH RECURSIVE` repeats a query until it finds nothing new:

```text
found:    Ben, Cem              the first query
          Dora                  invited by Ben or Cem
          Emil, Fay             invited by Dora
                                nobody: finished
```

The second query uses `found`, the table that it fills. It sees the rows that were new in the last round.

### Your task

Write the second query. It returns `id` and `name` of the members who were invited by somebody in `found`.

### It is a graph search

This is breadth-first search, written in SQL. The same works for folders, parts of machines, and friends of friends.
