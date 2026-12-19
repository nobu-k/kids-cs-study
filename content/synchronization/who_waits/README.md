A lock lets one thread in. Often, a few are fine: a database can serve 10 connections, a printer room has 3 printers. A **semaphore** counts the free places:

```text
2 places          inside       waiting
Ana enters        Ana
Ben enters        Ana Ben
Cem enters        Ana Ben      Cem          full
Ana leaves        Ben Cem                   the first one in the queue goes in
```

A lock is a semaphore with one place.

### Your task

Write `who_waits`. Each event is `"enter"` or `"leave"` with a name. Only somebody who is inside leaves. Return the names of those who are inside at the end, in the order in which they
went in, and of those who are waiting.

### Its inventor

Edsger Dijkstra described it in 1965. He called the operations P and V, after Dutch words. The name comes from the signals on railways.
