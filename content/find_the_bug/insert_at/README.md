`insert_at` inserts a value at a position of a list. All elements from this position on have to move
one place to the right. The function moves them, but the result looks strange.

### The method: pencil and paper

Take a sheet of paper and draw the list as a row of boxes. Then do exactly what the program says,
line by line. Do not do what it is *supposed* to do. Cross out an old value when a new one replaces
it.

```text
insert 9 at position 1 of  5 6 7

           +---+---+---+---+
           | 5 | 6 | 7 | 9 |     after the first line
           +---+---+---+---+
              0   1   2   3
```

This takes two minutes, and it is often the fastest way. While you write, you notice what you would
not notice while you read.

### Your task

Find the mistake and correct it.
