To compare the costs, the planner must know how many rows will match, *before* it has searched for them. So the database keeps a
**histogram**: how many rows are in each part of the range.

```text
year     1800 - 1900    400 books
         1900 - 2000   1000 books

from 1850 to 1950?     half of 400 + half of 1000 = 700
```

Inside of a bucket, it assumes that the rows are spread evenly. That is wrong, but good enough: it matters only whether there are 700 or
700,000.

### Your task

Write `estimate_rows`. Bucket `i` begins at `first + i * width` and contains `counts[i]` rows. Return the estimated number of rows between `low` and
`high`.
