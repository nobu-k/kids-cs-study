Nobody knows in advance how long a program will run, and you do not want a frozen mouse pointer until a video has been
converted. So the scheduler lets each program run only for a short **slice** of time. Then it goes back to the end of
the queue, and the next one continues:

```text
durations 5, 1, 2, and a slice of 2

time        0 1 2 3 4 5 6 7
program     0 0 1 2 2 0 0 0
```

A real slice is a few milliseconds long. That is so fast that everything seems to happen at the same time.

### Your task

Write `round_robin`. It returns the number of the running program for each unit of time. The queue and the list `left`, with
the time that each program still needs, are provided.

The first test shows your schedule as a picture, with a row for each program.
