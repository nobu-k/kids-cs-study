With addresses of 32 bits, there are a million pages. A table for all of them would take 4 MB, for each program, although most programs use only a few pages.

So the table itself is divided. The first part of the address chooses a small table in the **directory**, and the second part an entry in this table. Tables that nobody
needs do not exist:

```text
address      first 10 bits      next 10 bits      last 12 bits
                  |                  |                 |
directory    0: table ---+     5: frame 7     7 · 4096 + offset
             1: none     +-->  6: none
             2: none
```

### Your task

Write `walk`. `directory` maps a number to a table, and each table maps a number to a frame, a page of the real memory. Return the real address, or `None` if
something is missing.

### Today

Addresses have 48 bits or more, and there are four or five levels. So a single access to the memory would need five.
