The tables have no order of their own. `ORDER BY year` sorts all rows by one column, and `DESC` turns the order around.

```text
ORDER BY year            ORDER BY year DESC
Emma        1815         Kokoro      1914
Persuasion  1817         Botchan     1906
Botchan     1906         Persuasion  1817
Kokoro      1914         Emma        1815
```

Sorting is expensive: O(n log n), and the database has to read **all** rows before it can return the first one. So it avoids this step when it can read the
rows in the right order from an index.

### Your task

Write `sort_rows`. Rows with equal values stay in their old order.
