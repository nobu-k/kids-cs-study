What if nobody has written labels on the examples? A shop knows what its customers buy, but not which **groups** of customers there are. A program can
find groups on its own.

It begins with a few **centers** at arbitrary places. Each point belongs to the center that is closest to it:

```text
centers   0: (2, 2)     1: (8, 5)

(3, 1)  ->  0
(7, 7)  ->  1
```

### Your task

Write `nearest_center`. It returns the position of the closest center in the list. In the next section, the centers will move to the right places.
