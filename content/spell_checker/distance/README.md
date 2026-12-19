With `next_row`, the edit distance is easy: begin with the first row, calculate the next one for
each letter, and take the last entry of the last row.

```text
            l   a   n   e
        0   1   2   3   4       the first row
    p   1   1   2   3   4       next_row for p
    l   2   1   2   3   4       next_row for l
    a   3   2   1   2   3       next_row for a
    n   4   3   2   1   2       next_row for n. The distance is 2.
```

The first row belongs to no letters at all. To turn nothing into j letters, you have to insert all j
of them.

### Your task

Write `distance`.

### Cost

The table has O(m · n) entries, and all of them are calculated. But there are never more than two
rows in memory, so it needs only O(n) memory instead of O(m · n).
