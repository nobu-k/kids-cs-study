Reading is the way back. The rows follow each other without any gap:

```text
0 0 1 44   4   69 109 109 97   0 0 0 7   2   71 111
|________  |   |___________|   |______   |   |____|
 300       4    Emma            7        2    Go
 position                      position of the next row
```

Each row says how long it is. So you can find the next one only if you have read the one before.

### Your task

Write `read_rows`. It returns all rows as pairs of the number and the name.
