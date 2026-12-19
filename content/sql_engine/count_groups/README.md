`GROUP BY` makes one row out of all rows with the same value. Your database can only count them, but that is the most common case anyway:

```text
title        author_id             author_id   count
Emma         1             -->     1           2
Kokoro       3                     3           2
Persuasion   1
Botchan      3
```

A map does the work, as in the topic Hash map. The result is a table with **other columns** than before: the group, and `count`.

### Your task

Write `count_groups`. The groups are sorted by their value.

### Another way

If the rows are sorted already, equal values stand next to each other. Then counting needs no map, and no memory. Databases know both ways, and choose one.
