A program first reads a file. This takes 2 seconds, and cannot be shared. Then it works for 18 seconds, and this part can be
divided equally among all workers:

```text
workers      time                  how much faster
1            2 + 18      = 20      1
2            2 + 18 / 2  = 11      1.8
18           2 + 18 / 18 = 3       6.7
∞            2 + 0       = 2       10
```

### Your task

Write `speedup`. It returns how many times faster the program is with this number of workers than with a single one.

The first test draws your results: the number of workers grows from the left to the right. Each color is a program with a
different part that cannot be shared: 5 %, 10 % and 25 %.
