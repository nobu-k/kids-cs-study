If equal values are *not* next to each other, run lengths do not help. But there is another trick. A column with genres has a million rows, but only a few
**different** values. Write them into a dictionary, and store only their numbers:

```text
column       novel  science fiction  novel  poem  science fiction
dictionary   0: novel   1: science fiction   2: poem
codes        0      1                0      2     1
```

A code needs one byte, "science fiction" 15. And comparing numbers is faster than comparing texts.

### Your task

Write `use_dictionary`. It returns the dictionary and the codes. A value gets the next number when it appears for the first time.

### Both tricks together

Codes can be packed with run lengths again. Real column stores combine several such methods, and choose the best one for each column.
