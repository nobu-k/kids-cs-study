A table looks like a grid, but a disk stores only a long row of **bytes**, numbers from 0 to 255. So the database has to decide what each byte
means. This is the format for a book:

```text
number (4 bytes)   length   name
0   0   1   44     4        69  109 109 97
|_____________|    |        E   m   m   a
   1 · 256 + 44 = 300
```

Without the length, nobody would know where the name ends and the next row begins.

### Your task

Write `write_row`. It returns the bytes of one row: the number with four bytes, then the length of the name, then the name.

### Not every letter is one byte

`Č` needs two bytes in UTF-8. The length counts **bytes**, not letters. So encode the name first.
