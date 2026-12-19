`book JOIN author ON author_id = id` puts each row of the left table next to the matching rows of the right one:

```text
title    author_id       id   name              title    author_id   id   name
Emma     1               1    Austen    -->     Emma     1           1    Austen
Kokoro   3               3    Soseki            Kokoro   3           3    Soseki
```

The new table has the columns of **both**. Afterwards, the other steps do not notice that it was a join.

### Your task

Write `join`. Two loops are fine here.

### Faster

Two loops need n · m steps. You know better ways already: a hash map (topic Database) or two sorted tables (topic Query planner). The result is the same, so
you could replace this function at any time.
