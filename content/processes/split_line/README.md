A **shell** is the program that reads commands in a terminal. It is an ordinary program, and you write a small one now.

First, it splits the line into words. But what if the name of a file contains a space? Then quotation marks keep it together:

```text
copy "my letter.txt" backup

copy   my letter.txt   backup         three words, not four
```

### Your task

Write the loop of `split_line`. Spaces separate words, except between quotation marks. The marks themselves disappear. Several spaces count like one, so empty words
are left out at the end.

### Why names with spaces are a trap

Somebody forgets the marks in `delete my letter.txt`. The shell sees two names, and deletes two other files, if they exist.
