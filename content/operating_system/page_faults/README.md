If the programs need more memory than there is, some pages are moved to the disk. When a program needs such a page, it has
to be loaded again. The disk is about a thousand times slower, so this should happen rarely.

Which page should go? A good guess: the one that has **not been used for the longest time**. You know this rule from the
LRU cache.

```text
room for 3 pages
page      1     2     1     3     4        1
memory    1     1 2   2 1   2 1 3 1 3 4    3 4 1
          load  load        load  load,          2 has to go
```

### Your task

Write `page_faults`. It returns how often a page has to be loaded, including the first time.
