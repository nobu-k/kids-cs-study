Two people look at the photo of the same moment: the seat 12 is free. Both buy it. Each of them writes a new version, and neither has seen the other one.

So the database checks at the end, when a transaction wants to **commit**: has somebody else written one of my items since I began?

```text
time 10   1 begins
time 11   2 begins
time 15   2 writes seat 12 and commits      fine
time 18   1 writes seat 12 and commits      no! 2 has written it at 15, after 10
```

The first one wins. The other one is undone, and has to start again with a new photo. There, the seat is taken.

### Your task

Write `may_commit`. `commits` contains pairs of a time and the item that was written. A commit at the time `began` itself is on the photo.
