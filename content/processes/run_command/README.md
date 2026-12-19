The tools of Unix are small. They read lines, change them, and print lines:

```text
sort           sorts the lines
uniq           removes a line that is equal to the line directly before it
head 2         only the first 2 lines
grep cat       only the lines that contain cat
```

Why does `uniq` look only at the line before? Because then it needs almost no memory, even for a file with a billion lines. If you want to find all
duplicates, sort the lines first.

### Your task

Write the cases for `sort`, `head` and `uniq` in `run_command`. `grep` is there already.
