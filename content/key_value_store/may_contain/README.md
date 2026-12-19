Now ask the filter. There are only two answers:

- One of the three bits is **not** set: the key is certainly not in the table. Skip it.
- All three are set: **maybe**. Perhaps other keys have set the same bits by chance.

```text
bits                 x x . . x x x x . .
hen    1, 2, 3       2 is not set          certainly not
cow    0, 6, 7       all are set           maybe, but it was never added!
```

A wrong "maybe" costs one useless look into the table. A wrong "no" would be terrible, and it never happens.

### Your task

Write `may_contain` for the bits of a filter and a key.

### Where it is used

Databases do not search in files without the key. Browsers ask such a filter whether a page is dangerous, before they ask a server.
