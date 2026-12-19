A table has 100 GB, and the computer 8 GB of memory. How can the table be sorted? You cannot even load it.

The trick: load as much as fits, sort it, and write it back to the disk. Then take the next piece. After that, there are several **sorted runs**:

```text
room for 3:   5 2 8 | 1 9 4 | 7 3
              2 5 8 | 1 4 9 | 3 7
```

In the next section, they are merged.

### Your task

Write `sorted_runs`. It returns the list of the sorted pieces. Each has `room` numbers, and only the last one can have fewer.
