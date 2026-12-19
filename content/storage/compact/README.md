When a row is deleted, its slot becomes empty, and a hole remains between the other rows. There may be 50 free bytes in five holes, and still no
place for a row of 20 bytes.

So the database pushes the rows together now and then:

```text
before   | 0 | 1 | 2 |    | row 2 | (hole) | row 0 |
after    | 0 | 1 | 2 |             | row 2 | row 0 |
               empty, but the slot stays
```

An index somewhere says "page 7, slot 2". That must still be true afterwards. So the **slots keep their numbers**, and only the starts change.

### Your task

Write `compact`. It returns the new slots: pairs of start and length, or `None` for deleted rows. Row 0 is at the end of the page, and the others
follow in front of it.
