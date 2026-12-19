A program has 1000 pages, but at any moment it uses only a few of them, again and again. These are its **working set**:

```text
pages      1 2 1 2 1 | 7 8 9 7 8 9
           {1, 2}      {7, 8, 9}         3 pages are enough for this program
```

If each program has its working set in the memory, everything is fast. With one page less, almost every access has to wait for the disk. The computer is busy, and nothing
gets done. This is called **thrashing**. Then it is better to stop one program completely than to slow all of them down.

### Your task

Write `working_set`. It returns the greatest number of different pages in any `window` accesses in a row. If there are fewer accesses than that, count all of them.
